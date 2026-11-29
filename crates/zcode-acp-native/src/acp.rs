//! ACP (Agent Client Protocol) over newline-delimited JSON-RPC on stdio.
//!
//! Implements the subset WebMux uses: initialize, session/new, load, resume,
//! list, close, prompt, cancel, set_config_option, plus agent→client
//! `session/request_permission` and `elicitation/create`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

use zcode_server_client::rpc::{Event, ZcodeClient};

const PROMPT_CANCEL_GRACE: Duration = Duration::from_secs(8);
const CLIENT_REQUEST_TIMEOUT: Duration = Duration::from_secs(600);

type ClientPending = Arc<Mutex<HashMap<i64, oneshot::Sender<Result<Value, Value>>>>>;

pub enum Inbound {
    Message(Value),
    /// (session id, prompt serial) — a stale timer must not touch a newer prompt.
    CancelTimeout(String, u64),
    Eof,
}

#[derive(Clone)]
struct Requester {
    pending: ClientPending,
    out: mpsc::UnboundedSender<Value>,
    next_id: Arc<AtomicI64>,
}

impl Requester {
    async fn request(&self, method: &str, params: Value) -> Result<Value, Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, sender);
        let message = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        if self.out.send(message).is_err() {
            self.pending.lock().unwrap().remove(&id);
            return Err(json!({"code": -32603, "message": "client connection closed"}));
        }
        match tokio::time::timeout(CLIENT_REQUEST_TIMEOUT, receiver).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(json!({"code": -32603, "message": "client request cancelled"})),
            Err(_) => {
                self.pending.lock().unwrap().remove(&id);
                Err(json!({"code": -32603, "message": "client request timed out"}))
            }
        }
    }
}

struct Session {
    workspace: String,
    config: Vec<Value>,
    modes: Value,
    listen_id: u64,
    /// A cancel stops the session runtime, which drops the server-side event
    /// subscription. The next prompt must re-subscribe before sending.
    needs_resubscribe: bool,
    model_defaults: HashMap<String, String>,
}

struct Prompt {
    /// Monotonic serial so a cancel grace timer can tell which prompt it belongs to.
    serial: u64,
    acp_id: Value,
    cancelled: bool,
    turn_id: Option<String>,
}

pub struct Bridge {
    root: PathBuf,
    client: Arc<ZcodeClient>,
    out: mpsc::UnboundedSender<Value>,
    requester: Requester,
    sessions: HashMap<String, Session>,
    listen_sessions: HashMap<u64, String>,
    prompts: HashMap<String, Prompt>,
    next_prompt_serial: u64,
    project_by_root: HashMap<String, String>,
    inbound: mpsc::UnboundedSender<Inbound>,
}

impl Bridge {
    pub fn new(
        root: PathBuf,
        client: Arc<ZcodeClient>,
        out: mpsc::UnboundedSender<Value>,
        inbound: mpsc::UnboundedSender<Inbound>,
    ) -> Self {
        let pending: ClientPending = Arc::new(Mutex::new(HashMap::new()));
        Self {
            root,
            client,
            out: out.clone(),
            requester: Requester {
                pending,
                out,
                next_id: Arc::new(AtomicI64::new(1)),
            },
            sessions: HashMap::new(),
            listen_sessions: HashMap::new(),
            prompts: HashMap::new(),
            next_prompt_serial: 1,
            project_by_root: HashMap::new(),
            inbound,
        }
    }

    fn reply_ok(&self, id: &Value, result: Value) {
        let _ = self.out.send(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": result,
        }));
    }

    fn reply_err(&self, id: &Value, code: i64, message: impl Into<String>) {
        let message = message.into();
        let _ = self.out.send(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message },
        }));
        eprintln!("[zcode-acp-native] error: {message}");
    }

    fn update(&self, session_id: &str, update: Value) {
        let _ = self.out.send(json!({
            "jsonrpc": "2.0",
            "method": "session/update",
            "params": { "sessionId": session_id, "update": update },
        }));
    }

    pub async fn on_message(&mut self, message: Value) {
        let id = message.get("id").cloned();
        let method = message
            .get("method")
            .and_then(Value::as_str)
            .map(str::to_string);

        // Response to an agent→client request.
        if method.is_none() {
            if let Some(id) = id.as_ref().and_then(Value::as_i64) {
                let sender = self.requester.pending.lock().unwrap().remove(&id);
                if let Some(sender) = sender {
                    let result = if let Some(error) = message.get("error") {
                        Err(error.clone())
                    } else {
                        Ok(message.get("result").cloned().unwrap_or(Value::Null))
                    };
                    let _ = sender.send(result);
                }
            }
            return;
        }
        let method = method.unwrap();
        let params = message.get("params").cloned().unwrap_or(Value::Null);

        if id.is_none() {
            self.on_notification(&method, params).await;
            return;
        }
        let id = id.unwrap();
        if let Err(error) = self.on_request(&method, params, &id).await {
            self.reply_err(&id, -32000, error.to_string());
        }
    }

    async fn on_notification(&mut self, method: &str, params: Value) {
        match method {
            "session/cancel" => {
                let Some(session_id) = params.get("sessionId").and_then(Value::as_str) else {
                    return;
                };
                self.cancel_prompt(session_id).await;
            }
            "$/cancel_request" => {
                let request_id = params.get("requestId").cloned().unwrap_or(Value::Null);
                let session_id = self
                    .prompts
                    .iter()
                    .find(|(_, prompt)| prompt.acp_id == request_id)
                    .map(|(session, _)| session.clone());
                if let Some(session_id) = session_id {
                    self.cancel_prompt(&session_id).await;
                }
            }
            _ => {}
        }
    }

    async fn on_request(&mut self, method: &str, params: Value, id: &Value) -> Result<()> {
        match method {
            "initialize" => {
                self.reply_ok(
                    id,
                    json!({
                        "protocolVersion": 1,
                        "agentInfo": {
                            "name": "zcode-acp-native",
                            "title": "ZCode",
                            "version": env!("CARGO_PKG_VERSION"),
                        },
                        "agentCapabilities": {
                            "loadSession": true,
                            "promptCapabilities": {
                                "image": false,
                                "audio": false,
                                "embeddedContext": true,
                            },
                            "sessionCapabilities": {
                                "list": {},
                                "resume": {},
                                "close": {},
                            },
                        },
                    }),
                );
                Ok(())
            }
            "session/new" => self.session_new(params, id).await,
            "session/load" | "session/resume" => self.session_load(params, id, true).await,
            "session/list" => self.session_list(params, id).await,
            "session/close" => self.session_close(params, id).await,
            "session/prompt" => self.session_prompt(params, id).await,
            "session/set_config_option" => self.set_config_option(params, id).await,
            "session/set_mode" => self.session_set_mode(params, id).await,
            "session/cancel" => {
                // Tolerate the request form as well as the notification form.
                if let Some(session_id) = params.get("sessionId").and_then(Value::as_str) {
                    self.cancel_prompt(session_id).await;
                }
                self.reply_ok(id, Value::Null);
                Ok(())
            }
            other => Err(anyhow!("method not found: {other}")),
        }
    }

    async fn ensure_project(&mut self, cwd: &str) -> Result<String> {
        if let Some(project) = self.project_by_root.get(cwd) {
            return Ok(project.clone());
        }
        let projects = self
            .client
            .call(
                "project",
                "readProjects",
                vec![json!({})],
                Duration::from_secs(15),
            )
            .await
            .map_err(|error| anyhow!("project.readProjects: {error}"))?;
        let found = projects
            .as_array()
            .and_then(|projects| {
                projects.iter().find(|project| {
                    project.get("deleted").and_then(Value::as_bool) != Some(true)
                        && project
                            .get("roots")
                            .and_then(Value::as_array)
                            .map(|roots| {
                                roots.iter().any(|root| {
                                    root.get("rootPath").and_then(Value::as_str) == Some(cwd)
                                })
                            })
                            .unwrap_or(false)
                })
            })
            .and_then(|project| project.get("id").and_then(Value::as_str))
            .map(str::to_string);
        if let Some(project) = found {
            self.project_by_root
                .insert(cwd.to_string(), project.clone());
            return Ok(project);
        }
        let name = std::path::Path::new(cwd)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "workspace".to_string());
        let created = self
            .client
            .call(
                "project",
                "saveProject",
                vec![json!({ "name": name, "defaultName": name, "roots": [cwd] })],
                Duration::from_secs(15),
            )
            .await
            .map_err(|error| anyhow!("project.saveProject: {error}"))?;
        let id = created
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("project.saveProject returned no id"))?
            .to_string();
        self.project_by_root.insert(cwd.to_string(), id.clone());
        Ok(id)
    }

    async fn session_new(&mut self, params: Value, id: &Value) -> Result<()> {
        let cwd = params
            .get("cwd")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("session/new: missing cwd"))?
            .to_string();
        let project_id = self.ensure_project(&cwd).await?;
        let snapshot = self
            .client
            .call(
                "zcode-agent",
                "createSession",
                vec![json!({
                    "workspacePath": cwd,
                    "projectId": project_id,
                    "titleGenerationEnabled": false,
                })],
                Duration::from_secs(60),
            )
            .await
            .map_err(|error| anyhow!("createSession: {error}"))?;
        let session_id = snapshot
            .get("session")
            .and_then(|session| session.get("sessionId"))
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("createSession returned no sessionId"))?
            .to_string();
        let modes = modes_from_snapshot(&snapshot);
        let plan = self.read_plan(&session_id);
        let config = Self::with_plan_option(config_from_snapshot(&snapshot), plan);
        let model_defaults = model_defaults(&snapshot);
        let listen_id = self.subscribe(&cwd, &session_id).await?;
        self.sessions.insert(
            session_id.clone(),
            Session {
                workspace: cwd,
                config: config.clone(),
                modes: modes.clone(),
                listen_id,
                needs_resubscribe: false,
                model_defaults,
            },
        );
        self.reply_ok(
            id,
            json!({
                "sessionId": session_id,
                "modes": modes,
                "configOptions": config,
            }),
        );
        Ok(())
    }

    async fn session_load(&mut self, params: Value, id: &Value, replay: bool) -> Result<()> {
        let session_id = params
            .get("sessionId")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("missing sessionId"))?
            .to_string();
        let cwd = params
            .get("cwd")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| self.sessions.get(&session_id).map(|s| s.workspace.clone()))
            .ok_or_else(|| anyhow!("missing cwd"))?;

        let resumed = self
            .client
            .call(
                "zcode-agent",
                "resumeSession",
                vec![json!({ "workspacePath": cwd, "sessionId": session_id })],
                Duration::from_secs(60),
            )
            .await;
        let snapshot = match resumed {
            Ok(snapshot) => Some(snapshot),
            Err(error) => {
                // `resume` can reject an already-active session; history reads
                // still work, so log and continue.
                eprintln!("[zcode-acp-native] resumeSession: {error}");
                None
            }
        };

        // Read history now, but send it only after the setup response:
        // ACP clients (Martty in particular) discard session/update
        // notifications that arrive before the session is selected.
        let history = if replay {
            match self
                .client
                .call(
                    "zcode-agent",
                    "readSessionMessages",
                    vec![json!({ "workspacePath": cwd, "sessionId": session_id })],
                    Duration::from_secs(60),
                )
                .await
            {
                Ok(messages) => Some(messages),
                Err(error) => {
                    eprintln!("[zcode-acp-native] readSessionMessages: {error}");
                    None
                }
            }
        } else {
            None
        };

        let modes = snapshot
            .as_ref()
            .map(modes_from_snapshot)
            .unwrap_or_else(default_modes);
        let config = snapshot
            .as_ref()
            .map(|snapshot| {
                let plan = self.read_plan(&session_id);
                Self::with_plan_option(config_from_snapshot(snapshot), plan)
            })
            .unwrap_or_default();
        let model_defaults = snapshot.as_ref().map(model_defaults).unwrap_or_default();
        let listen_id = self.subscribe(&cwd, &session_id).await?;
        self.sessions.insert(
            session_id.clone(),
            Session {
                workspace: cwd,
                config: config.clone(),
                modes: modes.clone(),
                listen_id,
                needs_resubscribe: false,
                model_defaults,
            },
        );
        // Martty calls session/new when it attaches a durable terminal
        // session, and the wrapper rewrites that to session/resume. Its
        // client still parses the reply as NewSessionResponse, so echo the
        // session id here as well as the load/resume fields.
        self.reply_ok(
            id,
            json!({
                "sessionId": session_id,
                "modes": modes,
                "configOptions": config,
            }),
        );
        if let Some(history) = history {
            self.replay_messages(&session_id, &history);
        }
        Ok(())
    }

    async fn session_list(&mut self, params: Value, id: &Value) -> Result<()> {
        let cwd = params.get("cwd").and_then(Value::as_str).unwrap_or("");
        if cwd.is_empty() {
            self.reply_ok(id, json!({ "sessions": [] }));
            return Ok(());
        }
        let sessions = self
            .client
            .call(
                "zcode-agent",
                "listSessions",
                vec![json!({ "workspacePath": cwd, "limit": 200 })],
                Duration::from_secs(30),
            )
            .await
            .map_err(|error| anyhow!("listSessions: {error}"))?;
        let items: Vec<Value> = sessions
            .as_array()
            .map(|sessions| {
                sessions
                    .iter()
                    // An untitled session is one nobody prompted yet (or a
                    // stale /createSession shell). It should not be offered
                    // as a hybrid-resume candidate.
                    .filter(|session| {
                        session
                            .get("title")
                            .and_then(Value::as_str)
                            .is_some_and(|title| !title.is_empty())
                    })
                    .map(|session| {
                        json!({
                            "sessionId": session.get("sessionId").cloned().unwrap_or(Value::Null),
                            "cwd": session
                                .get("workspace")
                                .and_then(|workspace| workspace.get("workspacePath"))
                                .cloned()
                                .unwrap_or_else(|| json!(cwd)),
                            "title": session.get("title").cloned().unwrap_or(Value::Null),
                            "updatedAt": iso_time(
                                session.get("updatedAt").and_then(Value::as_i64).unwrap_or(0)
                            ),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        self.reply_ok(id, json!({ "sessions": items }));
        Ok(())
    }

    async fn session_close(&mut self, params: Value, id: &Value) -> Result<()> {
        let session_id = params
            .get("sessionId")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("session/close: missing sessionId"))?
            .to_string();
        let workspace = self
            .sessions
            .get(&session_id)
            .map(|session| session.workspace.clone());
        if let Some(workspace) = workspace {
            let _ = self
                .client
                .call(
                    "zcode-agent",
                    "closeSession",
                    vec![json!({ "workspacePath": workspace, "sessionId": session_id })],
                    Duration::from_secs(15),
                )
                .await;
        }
        if let Some(session) = self.sessions.remove(&session_id) {
            self.listen_sessions.remove(&session.listen_id);
            let _ = self.client.unsubscribe(session.listen_id).await;
        }
        self.prompts.remove(&session_id);
        self.reply_ok(id, Value::Null);
        Ok(())
    }

    async fn session_prompt(&mut self, params: Value, id: &Value) -> Result<()> {
        let session_id = params
            .get("sessionId")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("session/prompt: missing sessionId"))?
            .to_string();
        if self.prompts.contains_key(&session_id) {
            return Err(anyhow!("a prompt is already running for this session"));
        }
        let Some(session) = self.sessions.get(&session_id) else {
            return Err(anyhow!("unknown session: {session_id}"));
        };
        let workspace = session.workspace.clone();
        let content = prompt_text(&params);
        if content.is_empty() {
            return Err(anyhow!("session/prompt: empty prompt"));
        }

        // A cancel stopped the runtime that owned our event subscription.
        // Re-subscribe before this turn, otherwise turn.completed is never
        // delivered and the session/prompt reply never comes.
        let needs_resubscribe = self
            .sessions
            .get(&session_id)
            .map(|session| session.needs_resubscribe)
            .unwrap_or(false);
        if needs_resubscribe {
            self.resubscribe(&session_id, &workspace).await;
        }

        // A stopped resident runtime needs a reload before it accepts input.
        let _ = self
            .client
            .call(
                "zcode-agent",
                "ensureSessionReady",
                vec![json!({ "workspacePath": workspace, "sessionId": session_id })],
                Duration::from_secs(30),
            )
            .await;

        let result = self
            .client
            .call(
                "zcode-agent",
                "sendPrompt",
                vec![json!({
                    "workspacePath": workspace,
                    "sessionId": session_id,
                    "inputId": Uuid::new_v4().to_string(),
                    "content": content,
                })],
                Duration::from_secs(30),
            )
            .await
            .map_err(|error| anyhow!("sendPrompt: {error}"))?;
        if result.get("accepted").and_then(Value::as_bool) == Some(false) {
            return Err(anyhow!("prompt was not accepted"));
        }
        let serial = self.next_prompt_serial;
        self.next_prompt_serial += 1;
        self.prompts.insert(
            session_id.clone(),
            Prompt {
                serial,
                acp_id: id.clone(),
                cancelled: false,
                turn_id: None,
            },
        );
        // The response is sent when turn.completed / turn.failed arrives.
        Ok(())
    }

    async fn cancel_prompt(&mut self, session_id: &str) {
        let Some(prompt) = self.prompts.get_mut(session_id) else {
            return;
        };
        prompt.cancelled = true;
        let serial = prompt.serial;
        let Some(workspace) = self
            .sessions
            .get(session_id)
            .map(|session| session.workspace.clone())
        else {
            return;
        };
        let _ = self
            .client
            .call(
                "zcode-agent",
                "stopSessionRuntime",
                vec![json!({ "workspacePath": workspace, "sessionId": session_id })],
                Duration::from_secs(15),
            )
            .await;
        // stopSessionRuntime kills the runtime that owned the event stream.
        // Mark the session so the next prompt re-subscribes; otherwise its
        // turn.completed never arrives and the client hangs forever.
        if let Some(session) = self.sessions.get_mut(session_id) {
            session.needs_resubscribe = true;
        }
        self.spawn_cancel_timeout(session_id, serial);
    }

    fn spawn_cancel_timeout(&self, session_id: &str, serial: u64) {
        let inbound = self.inbound.clone();
        let session_id = session_id.to_string();
        tokio::spawn(async move {
            tokio::time::sleep(PROMPT_CANCEL_GRACE).await;
            let _ = inbound.send(Inbound::CancelTimeout(session_id, serial));
        });
    }

    fn plan_path(&self, session_id: &str) -> PathBuf {
        let safe: String = session_id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.root
            .join("run/plan-state")
            .join(format!("{safe}.json"))
    }

    fn read_plan(&self, session_id: &str) -> bool {
        fs::read_to_string(self.plan_path(session_id))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|value| value.get("plan").and_then(Value::as_bool))
            .unwrap_or(false)
    }

    fn write_plan(&self, session_id: &str, plan: bool) {
        let path = self.plan_path(session_id);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let record = json!({ "plan": plan });
        let _ = zcode_server_client::platform::atomic_write(
            &path,
            serde_json::to_vec(&record).unwrap_or_default(),
        );
    }

    fn with_plan_option(mut config: Vec<Value>, plan: bool) -> Vec<Value> {
        if !config
            .iter()
            .any(|option| option.get("id") == Some(&json!("plan")))
        {
            config.push(json!({
                "id": "plan",
                "name": "Plan mode",
                "category": "mode",
                "type": "boolean",
                "currentValue": plan,
            }));
        }
        config
    }

    fn update_plan_option(&mut self, session_id: &str, plan: bool) {
        self.write_plan(session_id, plan);
        if let Some(session) = self.sessions.get_mut(session_id) {
            for option in &mut session.config {
                if option.get("id") == Some(&json!("plan")) {
                    option["currentValue"] = json!(plan);
                }
            }
        }
    }

    fn base_mode(&self, session_id: &str) -> String {
        self.sessions
            .get(session_id)
            .and_then(|session| {
                session.config.iter().find_map(|option| {
                    if option.get("id") == Some(&json!("mode")) {
                        option
                            .get("currentValue")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    } else {
                        None
                    }
                })
            })
            .unwrap_or_else(|| "build".to_string())
    }

    async fn apply_mode(
        &mut self,
        session_id: &str,
        workspace: &str,
        mode: &str,
    ) -> std::result::Result<Value, zcode_server_client::rpc::RpcError> {
        self.client
            .call(
                "zcode-agent",
                "setMode",
                vec![json!({
                    "workspacePath": workspace,
                    "sessionId": session_id,
                    "mode": mode,
                })],
                Duration::from_secs(30),
            )
            .await
    }

    fn update_mode_state(&mut self, session_id: &str, mode: &str) {
        if let Some(session) = self.sessions.get_mut(session_id) {
            if let Some(current) = session.modes.get_mut("currentModeId") {
                *current = json!(mode);
            }
            for option in &mut session.config {
                if option.get("id").and_then(Value::as_str) == Some("mode") {
                    option["currentValue"] = json!(mode);
                }
            }
        }
    }

    async fn session_set_mode(&mut self, params: Value, id: &Value) -> Result<()> {
        let session_id = params
            .get("sessionId")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("session/set_mode: missing sessionId"))?
            .to_string();
        let mode = params
            .get("modeId")
            .or_else(|| params.get("mode"))
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("session/set_mode: missing modeId"))?
            .to_string();
        if !self.sessions.contains_key(&session_id) {
            return Err(anyhow!("unknown session: {session_id}"));
        }
        let workspace = self
            .sessions
            .get(&session_id)
            .map(|session| session.workspace.clone())
            .ok_or_else(|| anyhow!("unknown session: {session_id}"))?;
        if mode == "plan" {
            let _ = self.apply_mode(&session_id, &workspace, "plan").await?;
            self.update_plan_option(&session_id, true);
            let modes = self
                .sessions
                .get(&session_id)
                .map(|session| session.modes.clone())
                .unwrap_or_else(default_modes);
            self.reply_ok(id, json!({ "modes": modes }));
            return Ok(());
        }
        let snapshot = self.apply_mode(&session_id, &workspace, &mode).await?;
        // zcode CLI implements plan as planEnabled=true with mode "build":
        // safeParse rejects "plan" as a mode, so the snapshot cannot report
        // it. Keep "plan" locally after a successful setMode("plan").
        let persisted = if mode == "plan" {
            "plan".to_string()
        } else {
            snapshot
                .get("session")
                .and_then(|session| session.get("mode"))
                .and_then(Value::as_str)
                .unwrap_or(&mode)
                .to_string()
        };
        self.update_mode_state(&session_id, &persisted);
        if self.read_plan(&session_id) {
            self.update_plan_option(&session_id, false);
        }
        let modes = self
            .sessions
            .get(&session_id)
            .map(|session| session.modes.clone())
            .unwrap_or_else(default_modes);
        self.reply_ok(id, json!({ "modes": modes }));
        Ok(())
    }

    async fn set_config_option(&mut self, params: Value, id: &Value) -> Result<()> {
        let session_id = params
            .get("sessionId")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("set_config_option: missing sessionId"))?
            .to_string();
        let config_id = params
            .get("configId")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("set_config_option: missing configId"))?;
        let value = params
            .get("value")
            .cloned()
            .ok_or_else(|| anyhow!("set_config_option: missing value"))?;
        let Some(session) = self.sessions.get(&session_id) else {
            return Err(anyhow!("unknown session: {session_id}"));
        };
        let workspace = session.workspace.clone();

        if config_id == "plan" {
            let enabled = if params.get("type").and_then(Value::as_str) == Some("boolean")
                || value.is_boolean()
            {
                value.as_bool().unwrap_or(false)
            } else {
                return Err(anyhow!("plan option requires a boolean value"));
            };
            let target = if enabled {
                "plan".to_string()
            } else {
                self.base_mode(&session_id)
            };
            let _ = self.apply_mode(&session_id, &workspace, &target).await?;
            self.update_plan_option(&session_id, enabled);
            let config = self
                .sessions
                .get(&session_id)
                .map(|session| session.config.clone())
                .unwrap_or_default();
            self.reply_ok(id, json!({ "configOptions": config }));
            return Ok(());
        }

        let result = match config_id {
            "model" => {
                let text = value.as_str().unwrap_or_default();
                let (provider, model) = text
                    .split_once('\\')
                    .ok_or_else(|| anyhow!("invalid model value: {text}"))?;
                let level = session
                    .model_defaults
                    .get(text)
                    .cloned()
                    .or_else(|| {
                        session
                            .config
                            .iter()
                            .find(|option| {
                                option.get("id").and_then(Value::as_str) == Some("thought")
                            })
                            .and_then(|option| option.get("currentValue"))
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    })
                    .unwrap_or_else(|| "max".to_string());
                self.client
                    .call(
                        "zcode-agent",
                        "setModel",
                        vec![json!({
                            "workspacePath": workspace,
                            "sessionId": session_id,
                            "model": {
                                "providerId": provider,
                                "modelId": model,
                                "options": { "reasoningLevel": level },
                            },
                            "persistAsWorkspaceLastUsed": true,
                        })],
                        Duration::from_secs(30),
                    )
                    .await
            }
            "thought" => {
                self.client
                    .call(
                        "zcode-agent",
                        "setThoughtLevel",
                        vec![json!({
                            "workspacePath": workspace,
                            "sessionId": session_id,
                            "thoughtLevel": value,
                            "persistAsWorkspaceLastUsed": true,
                        })],
                        Duration::from_secs(30),
                    )
                    .await
            }
            "mode" => {
                let mode = value.as_str().unwrap_or("build").to_string();
                self.apply_mode(&session_id, &workspace, &mode).await
            }
            other => return Err(anyhow!("unsupported config option: {other}")),
        };

        match result {
            Ok(snapshot) => {
                if config_id == "mode" {
                    let requested = value.as_str().unwrap_or("build").to_string();
                    // See apply_mode: plan is planEnabled + mode build in
                    // zcode's CLI, so preserve it instead of the snapshot's
                    // build fallback.
                    let mode = if requested == "plan" {
                        "plan".to_string()
                    } else {
                        snapshot
                            .get("session")
                            .and_then(|session| session.get("mode"))
                            .and_then(Value::as_str)
                            .unwrap_or(&requested)
                            .to_string()
                    };
                    self.update_mode_state(&session_id, &mode);
                    let modes = self
                        .sessions
                        .get(&session_id)
                        .map(|session| session.modes.clone())
                        .unwrap_or_else(default_modes);
                    let config = self
                        .sessions
                        .get(&session_id)
                        .map(|session| session.config.clone())
                        .unwrap_or_default();
                    self.reply_ok(id, json!({ "modes": modes, "configOptions": config }));
                    return Ok(());
                }
                let plan = self.read_plan(&session_id);
                let config = Self::with_plan_option(config_from_snapshot(&snapshot), plan);
                if let Some(session) = self.sessions.get_mut(&session_id) {
                    if !config.is_empty() {
                        session.config = config.clone();
                    }
                }
                let config = self
                    .sessions
                    .get(&session_id)
                    .map(|session| session.config.clone())
                    .unwrap_or_default();
                self.reply_ok(id, json!({ "configOptions": config }));
            }
            Err(error) => return Err(anyhow!("set_config_option: {error}")),
        }
        Ok(())
    }

    async fn subscribe(&mut self, workspace: &str, session_id: &str) -> Result<u64> {
        if let Some(session) = self.sessions.get(session_id) {
            return Ok(session.listen_id);
        }
        let listen_id = self
            .client
            .listen(
                "zcode-agent",
                "onDynamicSessionEvent",
                json!({
                    "workspacePath": workspace,
                    "sessionId": session_id,
                    "deliveryKind": "desktop-continuous",
                    "includeSnapshot": false,
                }),
            )
            .await
            .map_err(|error| anyhow!("subscribe: {error}"))?;
        self.listen_sessions
            .insert(listen_id, session_id.to_string());
        Ok(listen_id)
    }

    /// Replace a session's event subscription. `stopSessionRuntime` tears down
    /// the runtime the old listener was attached to, so later turns need a
    /// fresh listener to receive `turn.completed`.
    async fn resubscribe(&mut self, session_id: &str, workspace: &str) {
        let Some(session) = self.sessions.get_mut(session_id) else {
            return;
        };
        let old = session.listen_id;
        self.listen_sessions.remove(&old);
        let _ = self.client.unsubscribe(old).await;
        let params = json!({
            "workspacePath": workspace,
            "sessionId": session_id,
            "deliveryKind": "desktop-continuous",
            "includeSnapshot": false,
        });
        match self
            .client
            .listen("zcode-agent", "onDynamicSessionEvent", params)
            .await
        {
            Ok(new_id) => {
                session.listen_id = new_id;
                session.needs_resubscribe = false;
                self.listen_sessions.insert(new_id, session_id.to_string());
            }
            Err(error) => {
                eprintln!("[zcode-acp-native] resubscribe failed: {error}");
            }
        }
    }

    pub async fn on_event(&mut self, event: Event) {
        match event {
            Event::Closed => {
                eprintln!("[zcode-acp-native] zcode-server connection closed");
            }
            Event::Error { listen_id, value } => {
                eprintln!("[zcode-acp-native] event {listen_id} error: {value}");
            }
            Event::Data { listen_id, value } => {
                let Some(session_id) = self.listen_sessions.get(&listen_id).cloned() else {
                    return;
                };
                self.on_envelope(&session_id, value).await;
            }
        }
    }

    async fn on_envelope(&mut self, session_id: &str, value: Value) {
        match value.get("type").and_then(Value::as_str) {
            Some("session.event") => {
                if let Some(event) = value.get("event") {
                    self.on_session_event(session_id, event).await;
                }
            }
            Some("state.updated") => {
                if let Some(notification) = value.get("notification") {
                    self.on_state_updated(session_id, notification);
                }
            }
            _ => {}
        }
    }

    fn on_state_updated(&mut self, session_id: &str, notification: &Value) {
        let patch = notification.get("patch").unwrap_or(&Value::Null);
        let mode = patch
            .get("mode")
            .and_then(|mode| mode.get("current"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let Some(mode) = mode else {
            return;
        };
        if let Some(session) = self.sessions.get_mut(session_id) {
            session.modes = json!({
                "currentModeId": mode,
                "availableModes": default_modes()["availableModes"].clone(),
            });
        }
        self.update(
            session_id,
            json!({
                "sessionUpdate": "current_mode_update",
                "currentModeId": mode,
            }),
        );
    }

    async fn on_session_event(&mut self, session_id: &str, event: &Value) {
        let event_type = event.get("type").and_then(Value::as_str).unwrap_or("");
        let payload = event.get("payload").cloned().unwrap_or(Value::Null);
        let event_turn = event.get("turnId").and_then(Value::as_str);
        if let Some(prompt) = self.prompts.get_mut(session_id) {
            if event_type == "turn.started" {
                if prompt.turn_id.is_none() {
                    prompt.turn_id = event_turn.map(str::to_string);
                }
            } else if let (Some(active), Some(turn)) = (prompt.turn_id.as_deref(), event_turn) {
                if active != turn {
                    return;
                }
            }
        }
        match event_type {
            "session.titleUpdated" => {
                if let Some(title) = payload.get("title").and_then(Value::as_str) {
                    self.update(
                        session_id,
                        json!({
                            "sessionUpdate": "session_info_update",
                            "title": title,
                            "updatedAt": chrono::Utc::now().to_rfc3339(),
                        }),
                    );
                }
            }
            "model.streaming" => {
                let kind = payload.get("kind").and_then(Value::as_str).unwrap_or("");
                let delta = payload.get("delta").and_then(Value::as_str).unwrap_or("");
                if delta.is_empty() {
                    return;
                }
                let message_id = payload.get("assistantMessageId").cloned();
                let update_kind = match kind {
                    "text_delta" => "agent_message_chunk",
                    "reasoning_delta" => "agent_thought_chunk",
                    _ => return,
                };
                let mut update = json!({
                    "sessionUpdate": update_kind,
                    "content": { "type": "text", "text": delta },
                });
                if let Some(message_id) = message_id {
                    update["messageId"] = message_id;
                }
                self.update(session_id, update);
            }
            "tool.updated" => {
                for update in tool_updates(&payload) {
                    self.update(session_id, update);
                }
            }
            "session.updated" => {
                if let Some(usage) = payload.get("usage") {
                    let used = usage
                        .get("inputTokens")
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                    let size = payload
                        .get("contextWindow")
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                    if used > 0 && size > 0 {
                        self.update(
                            session_id,
                            json!({
                                "sessionUpdate": "usage_update",
                                "used": used,
                                "size": size,
                            }),
                        );
                    }
                }
            }
            // zcode-server 4.0.0 emits "permission.requested".
            "permission.request" | "permission.requested" => {
                self.start_permission(session_id, &payload).await;
            }
            "userInput.request" => {
                self.start_user_input(session_id, &payload).await;
            }
            "turn.completed" => {
                if self.prompt_matches_turn(session_id, event_turn) {
                    self.finish_prompt(session_id, false, &payload).await;
                }
            }
            "turn.failed" => {
                if self.prompt_matches_turn(session_id, event_turn) {
                    self.finish_prompt(session_id, true, &payload).await;
                }
            }
            _ => {}
        }
    }

    fn prompt_matches_turn(&self, session_id: &str, turn: Option<&str>) -> bool {
        match (self.prompts.get(session_id), turn) {
            (Some(prompt), Some(turn)) => prompt
                .turn_id
                .as_deref()
                .map(|active| active == turn)
                .unwrap_or(true),
            _ => true,
        }
    }

    async fn finish_prompt(&mut self, session_id: &str, failed: bool, payload: &Value) {
        let Some(prompt) = self.prompts.remove(session_id) else {
            return;
        };
        if prompt.cancelled {
            self.reply_ok(&prompt.acp_id, json!({ "stopReason": "cancelled" }));
            return;
        }
        if failed {
            let message = payload
                .get("error")
                .and_then(|error| error.get("message"))
                .and_then(Value::as_str)
                .or_else(|| payload.get("resultType").and_then(Value::as_str))
                .unwrap_or("turn failed");
            self.reply_err(&prompt.acp_id, -32000, message);
            return;
        }
        let stop_reason = match payload.get("resultType").and_then(Value::as_str) {
            Some("max_tokens") => "max_tokens",
            Some("refusal") => "refusal",
            _ => "end_turn",
        };
        self.reply_ok(&prompt.acp_id, json!({ "stopReason": stop_reason }));
    }

    async fn start_permission(&self, session_id: &str, payload: &Value) {
        let request = payload
            .get("request")
            .cloned()
            .unwrap_or_else(|| payload.clone());
        let request_id = request
            .get("requestId")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let workspace = match self.sessions.get(session_id) {
            Some(session) => session.workspace.clone(),
            None => return,
        };
        let options: Vec<Value> = request
            .get("options")
            .and_then(Value::as_array)
            .map(|options| {
                options
                    .iter()
                    .map(|option| {
                        // zcode-server emits `deny`, but ACP only allows
                        // reject_once / reject_always as option kinds.
                        let raw_kind = option.get("kind").and_then(Value::as_str).unwrap_or("");
                        let kind = match raw_kind {
                            "deny" | "reject" => "reject_once",
                            other => other,
                        };
                        json!({
                            "optionId": option.get("optionId").cloned().unwrap_or(Value::Null),
                            "name": option.get("name").cloned().unwrap_or(Value::Null),
                            "kind": kind,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let tool_call = json!({
            "toolCallId": request.get("toolCallId").cloned().unwrap_or_else(|| json!(request_id)),
            "title": request.get("toolName").cloned().unwrap_or_else(|| json!("Permission required")),
            "kind": "other",
            "status": "pending",
            "rawInput": request.get("input").cloned().unwrap_or(Value::Null),
        });
        let params = json!({
            "sessionId": session_id,
            "toolCall": tool_call,
            "options": options.clone(),
        });
        let request_id_for_reply = request_id.clone();
        let requester = self.requester.clone();
        let client = Arc::clone(&self.client);
        let session_id = session_id.to_string();
        tokio::spawn(async move {
            let selected = match requester
                .request("session/request_permission", params)
                .await
            {
                Ok(result) => {
                    let outcome = result.get("outcome").cloned().unwrap_or(Value::Null);
                    if outcome.get("outcome").and_then(Value::as_str) == Some("cancelled") {
                        None
                    } else {
                        outcome
                            .get("optionId")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    }
                }
                Err(error) => {
                    eprintln!("[zcode-acp-native] permission request failed: {error}");
                    None
                }
            };
            let option_id = selected.unwrap_or_else(|| deny_option(&options));
            let _ = client
                .call(
                    "zcode-task",
                    "respondPermission",
                    vec![json!({
                        "taskId": session_id,
                        "workspacePath": workspace,
                        "requestId": request_id_for_reply,
                        "optionId": option_id,
                    })],
                    Duration::from_secs(15),
                )
                .await;
        });
    }

    async fn start_user_input(&self, session_id: &str, payload: &Value) {
        let request = payload
            .get("request")
            .cloned()
            .unwrap_or_else(|| payload.clone());
        let request_id = request
            .get("requestId")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let workspace = match self.sessions.get(session_id) {
            Some(session) => session.workspace.clone(),
            None => return,
        };
        let question = request
            .get("questions")
            .and_then(Value::as_array)
            .and_then(|questions| questions.first())
            .cloned();
        let Some(question) = question else {
            // Non-form input (e.g. plan approval without questions): decline
            // rather than leave the turn waiting forever.
            let client = Arc::clone(&self.client);
            let session_id = session_id.to_string();
            tokio::spawn(async move {
                let _ = client
                    .call(
                        "zcode-task",
                        "respondElicitation",
                        vec![json!({
                            "taskId": session_id,
                            "workspacePath": workspace,
                            "requestId": request_id,
                            "action": "decline",
                        })],
                        Duration::from_secs(15),
                    )
                    .await;
            });
            return;
        };
        let text = question
            .get("question")
            .and_then(Value::as_str)
            .unwrap_or("Input required")
            .to_string();
        let header = question
            .get("header")
            .and_then(Value::as_str)
            .unwrap_or(&text)
            .to_string();
        let labels: Vec<Value> = question
            .get("options")
            .and_then(Value::as_array)
            .map(|options| {
                options
                    .iter()
                    .filter_map(|option| option.get("label").cloned())
                    .collect()
            })
            .unwrap_or_default();
        let property = if labels.is_empty() {
            json!({ "type": "string", "title": header })
        } else {
            json!({ "type": "string", "title": header, "enum": labels })
        };
        let params = json!({
            "mode": "form",
            "sessionId": session_id,
            "message": text,
            "requestedSchema": {
                "type": "object",
                "properties": { "answer": property },
                "required": ["answer"],
            },
        });
        let requester = self.requester.clone();
        let client = Arc::clone(&self.client);
        let session_id = session_id.to_string();
        tokio::spawn(async move {
            let response = requester.request("elicitation/create", params).await;
            let (action, answer) = match response {
                Ok(result) => {
                    let action = result
                        .get("action")
                        .and_then(Value::as_str)
                        .unwrap_or("decline")
                        .to_string();
                    let answer = result
                        .get("content")
                        .and_then(|content| content.get("answer"))
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    (action, answer)
                }
                Err(error) => {
                    eprintln!("[zcode-acp-native] elicitation failed: {error}");
                    ("decline".to_string(), None)
                }
            };
            let mut params = json!({
                "taskId": session_id,
                "workspacePath": workspace,
                "requestId": request_id,
                "action": action,
            });
            if let Some(answer) = answer {
                let mut answers = serde_json::Map::new();
                answers.insert(text.clone(), json!(answer));
                params["content"] = json!({ "answers": answers });
            }
            let _ = client
                .call(
                    "zcode-task",
                    "respondElicitation",
                    vec![params],
                    Duration::from_secs(15),
                )
                .await;
        });
    }

    fn replay_messages(&self, session_id: &str, messages: &Value) {
        let Some(messages) = messages.as_array() else {
            return;
        };
        for message in messages {
            let role = message
                .get("info")
                .and_then(|info| info.get("role"))
                .and_then(Value::as_str)
                .unwrap_or("assistant");
            let kind = if role == "user" {
                "user_message_chunk"
            } else {
                "agent_message_chunk"
            };
            let message_id = message.get("info").and_then(|info| info.get("id")).cloned();
            let Some(parts) = message.get("parts").and_then(Value::as_array) else {
                continue;
            };
            for part in parts {
                match part.get("type").and_then(Value::as_str) {
                    Some("text") => {
                        let Some(text) = part.get("text").and_then(Value::as_str) else {
                            continue;
                        };
                        let mut update = json!({
                            "sessionUpdate": kind,
                            "content": { "type": "text", "text": text },
                        });
                        if let Some(message_id) = message_id.clone() {
                            update["messageId"] = message_id;
                        }
                        self.update(session_id, update);
                    }
                    Some("tool") => {
                        let call_id = part
                            .get("callID")
                            .or_else(|| part.get("callId"))
                            .and_then(Value::as_str)
                            .unwrap_or("tool");
                        let title = part.get("tool").and_then(Value::as_str).unwrap_or("tool");
                        let status = part
                            .get("state")
                            .and_then(|state| state.get("status"))
                            .and_then(Value::as_str)
                            .unwrap_or("completed");
                        self.update(
                            session_id,
                            json!({
                                "sessionUpdate": "tool_call",
                                "toolCallId": call_id,
                                "title": title,
                                "kind": "other",
                                "status": if status == "running" { "in_progress" } else { status },
                            }),
                        );
                    }
                    _ => {}
                }
            }
        }
    }
}

fn prompt_text(params: &Value) -> String {
    params
        .get("prompt")
        .and_then(Value::as_array)
        .map(|blocks| {
            blocks
                .iter()
                .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|block| block.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn tool_updates(payload: &Value) -> Vec<Value> {
    let call_id = payload
        .get("toolCallId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if call_id.is_empty() {
        return Vec::new();
    }
    match payload.get("kind").and_then(Value::as_str).unwrap_or("") {
        "scheduled" => vec![json!({
            "sessionUpdate": "tool_call",
            "toolCallId": call_id,
            "title": payload.get("toolName").and_then(Value::as_str).unwrap_or("tool"),
            "kind": "other",
            "status": "pending",
        })],
        "started" => vec![json!({
            "sessionUpdate": "tool_call_update",
            "toolCallId": call_id,
            "status": "in_progress",
        })],
        "result" => {
            let result = payload.get("result").cloned().unwrap_or(Value::Null);
            let success = result
                .get("success")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let mut update = json!({
                "sessionUpdate": "tool_call_update",
                "toolCallId": call_id,
                "status": if success { "completed" } else { "failed" },
                "rawOutput": result,
            });
            if let Some(text) = result.get("content").and_then(Value::as_str) {
                update["content"] = json!([{
                    "type": "content",
                    "content": { "type": "text", "text": text },
                }]);
            }
            vec![update]
        }
        _ => Vec::new(),
    }
}

fn deny_option(options: &[Value]) -> String {
    options
        .iter()
        .find(|option| {
            option
                .get("kind")
                .and_then(Value::as_str)
                .map(|kind| {
                    let kind = kind.to_lowercase();
                    kind.contains("deny") || kind.contains("reject")
                })
                .unwrap_or(false)
        })
        .or_else(|| options.first())
        .and_then(|option| option.get("optionId").and_then(Value::as_str))
        .unwrap_or("deny")
        .to_string()
}

fn iso_time(ms: i64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ms)
        .map(|time| time.to_rfc3339())
        .unwrap_or_default()
}

fn default_modes() -> Value {
    json!({
        "currentModeId": "build",
        "availableModes": [
            { "id": "plan", "name": "Plan" },
            { "id": "build", "name": "Build" },
            { "id": "edit", "name": "Edit" },
            { "id": "guarded", "name": "Guarded" },
            { "id": "yolo", "name": "Yolo" },
        ],
    })
}

fn modes_from_snapshot(snapshot: &Value) -> Value {
    let mode = snapshot
        .get("session")
        .and_then(|session| session.get("mode"))
        .and_then(Value::as_str)
        .unwrap_or("build");
    let mut modes = default_modes();
    modes["currentModeId"] = json!(mode);
    modes
}

fn model_defaults(snapshot: &Value) -> HashMap<String, String> {
    let mut defaults = HashMap::new();
    let Some(available) = snapshot
        .get("settings")
        .and_then(|settings| settings.get("model"))
        .and_then(|model| model.get("available"))
        .and_then(Value::as_array)
    else {
        return defaults;
    };
    for entry in available {
        let provider = entry
            .get("ref")
            .and_then(|reference| reference.get("providerId"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let id = entry
            .get("ref")
            .and_then(|reference| reference.get("modelId"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if provider.is_empty() || id.is_empty() {
            continue;
        }
        if let Some(level) = entry
            .get("reasoning")
            .and_then(|reasoning| reasoning.get("defaultLevel"))
            .and_then(Value::as_str)
        {
            defaults.insert(format!("{provider}\\{id}"), level.to_string());
        }
    }
    defaults
}

fn config_from_snapshot(snapshot: &Value) -> Vec<Value> {
    let Some(model) = snapshot
        .get("settings")
        .and_then(|settings| settings.get("model"))
    else {
        return Vec::new();
    };
    let current = model.get("current").cloned().unwrap_or(Value::Null);
    let current_provider = current
        .get("providerId")
        .and_then(Value::as_str)
        .unwrap_or("");
    let current_model = current.get("modelId").and_then(Value::as_str).unwrap_or("");
    let current_value = if current_provider.is_empty() {
        String::new()
    } else {
        format!("{current_provider}\\{current_model}")
    };
    let mut options = Vec::new();
    let mut reasoning_levels: Vec<Value> = Vec::new();
    if let Some(available) = model.get("available").and_then(Value::as_array) {
        for entry in available {
            let provider = entry
                .get("ref")
                .and_then(|reference| reference.get("providerId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let id = entry
                .get("ref")
                .and_then(|reference| reference.get("modelId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if provider.is_empty() || id.is_empty() {
                continue;
            }
            options.push(json!({
                "value": format!("{provider}\\{id}"),
                "name": entry.get("label").and_then(Value::as_str).unwrap_or(id),
            }));
            if provider == current_provider && id == current_model {
                if let Some(levels) = entry
                    .get("reasoning")
                    .and_then(|reasoning| reasoning.get("levels"))
                    .and_then(Value::as_array)
                {
                    reasoning_levels = levels
                        .iter()
                        .filter_map(|level| {
                            let value = level.get("value").and_then(Value::as_str)?;
                            Some(json!({ "value": value, "name": value }))
                        })
                        .collect();
                }
            }
        }
    }
    // zcode has a real build/plan/edit/guarded/yolo mode and setMode is
    // already wired in set_config_option, so expose it as a select too.
    let mode = snapshot
        .get("session")
        .and_then(|session| session.get("mode"))
        .and_then(Value::as_str)
        .unwrap_or("build");
    let mode_options = default_modes()
        .get("availableModes")
        .and_then(Value::as_array)
        .map(|modes| {
            modes
                .iter()
                .filter(|entry| entry.get("id").and_then(Value::as_str) != Some("plan"))
                .map(|entry| {
                    json!({
                        "value": entry.get("id").cloned().unwrap_or(Value::Null),
                        "name": entry.get("name").cloned().unwrap_or(Value::Null),
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut mode_options = mode_options;
    if !mode_options
        .iter()
        .any(|option| option.get("value") == Some(&json!("auto")))
    {
        mode_options.push(json!({ "value": "auto", "name": "Auto" }));
    }
    let mut config = vec![
        json!({
            "id": "mode",
            "name": "Mode",
            "category": "mode",
            "type": "select",
            "currentValue": mode,
            "options": mode_options,
        }),
        json!({
            "id": "model",
            "name": "Model",
            "category": "model",
            "type": "select",
            "currentValue": current_value,
            "options": options,
        }),
    ];
    if !reasoning_levels.is_empty() {
        let current_level = current
            .get("options")
            .and_then(|options| options.get("reasoningLevel"))
            .and_then(Value::as_str)
            .unwrap_or("max");
        config.push(json!({
            "id": "thought",
            "name": "Thinking",
            "category": "thought",
            "type": "select",
            "currentValue": current_level,
            "options": reasoning_levels,
        }));
    }
    config
}

pub async fn run_acp(
    client: Arc<ZcodeClient>,
    mut events: mpsc::UnboundedReceiver<Event>,
    root: &Path,
) -> Result<()> {
    let (out_tx, mut out_rx) = mpsc::unbounded_channel::<Value>();
    let (in_tx, mut in_rx) = mpsc::unbounded_channel::<Inbound>();

    tokio::spawn(async move {
        let mut stdout = tokio::io::BufWriter::new(tokio::io::stdout());
        while let Some(message) = out_rx.recv().await {
            let line = match serde_json::to_vec(&message) {
                Ok(line) => line,
                Err(_) => continue,
            };
            if stdout.write_all(&line).await.is_err() {
                break;
            }
            if stdout.write_all(b"\n").await.is_err() {
                break;
            }
            let _ = stdout.flush().await;
        }
    });

    {
        let in_tx = in_tx.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(tokio::io::stdin()).lines();
            loop {
                match lines.next_line().await {
                    Ok(Some(line)) => {
                        if line.trim().is_empty() {
                            continue;
                        }
                        if let Ok(message) = serde_json::from_str::<Value>(&line) {
                            if in_tx.send(Inbound::Message(message)).is_err() {
                                break;
                            }
                        }
                    }
                    Ok(None) | Err(_) => {
                        let _ = in_tx.send(Inbound::Eof);
                        break;
                    }
                }
            }
        });
    }

    let mut bridge = Bridge::new(root.to_path_buf(), client, out_tx.clone(), in_tx.clone());
    loop {
        tokio::select! {
            inbound = in_rx.recv() => {
                match inbound {
                    Some(Inbound::Message(message)) => bridge.on_message(message).await,
                    Some(Inbound::CancelTimeout(session, serial)) => {
                        // The cancel grace fired; answer if *that* turn never ended.
                        // A newer prompt with the same session must stay untouched.
                        bridge.on_cancel_timeout(&session, serial).await;
                    }
                    Some(Inbound::Eof) | None => break,
                }
            }
            event = events.recv() => {
                match event {
                    Some(event) => bridge.on_event(event).await,
                    None => break,
                }
            }
            _ = tokio::signal::ctrl_c() => break,
        }
    }
    Ok(())
}

impl Bridge {
    pub async fn on_cancel_timeout(&mut self, session_id: &str, serial: u64) {
        if !cancel_timeout_applies(self.prompts.get(session_id), serial) {
            return;
        }
        let prompt = self.prompts.remove(session_id).unwrap();
        self.reply_ok(&prompt.acp_id, json!({ "stopReason": "cancelled" }));
    }
}

/// A grace timer only answers the prompt that was actually cancelled. A turn
/// that finished on its own, or a newer prompt that replaced the cancelled one
/// before the timer fired, must be left alone — otherwise the new prompt never
/// gets its `session/prompt` response and the client hangs.
fn cancel_timeout_applies(prompt: Option<&Prompt>, serial: u64) -> bool {
    prompt
        .map(|prompt| prompt.serial == serial && prompt.cancelled)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prompt(serial: u64, cancelled: bool) -> Prompt {
        Prompt {
            serial,
            acp_id: json!(1),
            cancelled,
            turn_id: None,
        }
    }

    #[test]
    fn grace_timer_answers_only_its_own_cancelled_prompt() {
        assert!(cancel_timeout_applies(Some(&prompt(7, true)), 7));
    }

    #[test]
    fn stale_grace_timer_does_not_consume_a_newer_prompt() {
        // Turn 1 was cancelled (serial 7, grace scheduled), finished via
        // turn.completed, and WebMux force-interjected a new prompt (serial 8)
        // before the timer fired. The old timer must not touch serial 8 —
        // doing so used to strand the new session/prompt without a response.
        assert!(!cancel_timeout_applies(Some(&prompt(8, false)), 7));
    }

    #[test]
    fn grace_timer_ignores_a_finished_prompt() {
        assert!(!cancel_timeout_applies(None, 7));
    }
}
