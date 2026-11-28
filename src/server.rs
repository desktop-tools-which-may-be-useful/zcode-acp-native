//! zcode-server discovery, ownership and lifetime.
//!
//! Rules (see docs/design.md):
//!   * a service-owned root is attach-only; never started or stopped by us
//!   * every other root (global on-demand or instance-local) uses the same
//!     refcounted lifecycle: a shared flock, last-client stop, and a detached
//!     reaper after SIGKILL. The root decides locality; service detection
//!     naturally finds nothing in a multi-instance root.

use crate::config::is_our_instance;
use crate::rpc::ZcodeClient;
use std::fs::{self, File, OpenOptions};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

fn debug_log(message: String) {
    if std::env::var("ZCODE_ACP_DEBUG")
        .map(|value| value == "1")
        .unwrap_or(false)
    {
        eprintln!("{message}");
    }
}

pub const SERVER_INFO_TIMEOUT_MS: u64 = 800;

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ServerStatus {
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub pid: u32,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub protocol_version: u32,
    #[serde(default)]
    pub service_registered: bool,
    #[serde(default)]
    pub running_task_count: u32,
}

impl ServerStatus {
    pub fn is_ready(&self) -> bool {
        self.state == "ready" && self.port > 0 && self.pid > 0 && pid_alive(self.pid)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OwnerRecord {
    pub mode: String,
    #[serde(default)]
    pub supervisor_pid: u32,
    pub started_at: i64,
}

pub fn read_status(root: &Path) -> Option<ServerStatus> {
    let text = fs::read_to_string(root.join("run/status.json")).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn read_token(root: &Path) -> Option<String> {
    let token = fs::read_to_string(root.join("run/ingress-token")).ok()?;
    let token = token.trim().to_string();
    (!token.is_empty()).then_some(token)
}

fn read_owner(root: &Path) -> Option<OwnerRecord> {
    let text = fs::read_to_string(root.join("run/acp-owner.json")).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_owner(root: &Path, mode: &str, supervisor_pid: u32) -> Result<()> {
    fs::create_dir_all(root.join("run"))?;
    let record = OwnerRecord {
        mode: mode.to_string(),
        supervisor_pid,
        started_at: chrono::Utc::now().timestamp_millis(),
    };
    let path = root.join("run/acp-owner.json");
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec(&record)?)?;
    fs::rename(tmp, path)?;
    Ok(())
}

fn remove_owner(root: &Path) {
    let _ = fs::remove_file(root.join("run/acp-owner.json"));
}

pub fn pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe { libc::kill(pid as i32, 0) == 0 }
}

pub fn service_descriptor(root: &Path) -> Option<PathBuf> {
    let dir = root.join("service");
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".service") || name.ends_with(".plist") || name.ends_with(".json") {
            return Some(entry.path());
        }
    }
    None
}

pub fn is_service_owned(root: &Path) -> bool {
    service_descriptor(root).is_some()
        || read_status(root)
            .map(|status| status.service_registered)
            .unwrap_or(false)
}

fn server_info_ok(status: &ServerStatus) -> bool {
    if !status.is_ready() {
        return false;
    }
    let host = if status.host.is_empty() {
        "127.0.0.1"
    } else {
        &status.host
    };
    let url = format!("http://{host}:{}/api/server-info", status.port);
    ureq::get(&url)
        .timeout(Duration::from_millis(SERVER_INFO_TIMEOUT_MS))
        .call()
        .ok()
        .and_then(|response| response.into_string().ok())
        .and_then(|body| serde_json::from_str::<serde_json::Value>(&body).ok())
        .map(|value| value.get("protocolVersion").and_then(|v| v.as_u64()) == Some(1))
        .unwrap_or(false)
}

pub fn is_healthy(root: &Path) -> bool {
    read_status(root)
        .as_ref()
        .map(server_info_ok)
        .unwrap_or(false)
}

fn flock(file: &File, op: i32) -> std::io::Result<()> {
    let rc = unsafe { libc::flock(file.as_raw_fd(), op) };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

fn open_lock(root: &Path, name: &str) -> Result<File> {
    fs::create_dir_all(root.join("run"))?;
    Ok(OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(root.join("run").join(name))?)
}

struct FileLock {
    file: File,
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let _ = flock(&self.file, libc::LOCK_UN);
    }
}

fn lock_exclusive(root: &Path, name: &str) -> Result<FileLock> {
    let file = open_lock(root, name)?;
    flock(&file, libc::LOCK_EX)?;
    Ok(FileLock { file })
}

fn try_lock_exclusive(root: &Path, name: &str) -> Result<Option<FileLock>> {
    let file = open_lock(root, name)?;
    match flock(&file, libc::LOCK_EX | libc::LOCK_NB) {
        Ok(()) => Ok(Some(FileLock { file })),
        Err(error) if error.raw_os_error() == Some(libc::EWOULDBLOCK) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub struct ServerGuard {
    root: PathBuf,
    binary: PathBuf,
    owned: bool,
    service_owned: bool,
    supervisor_pid: Option<u32>,
    clients_lock: Option<FileLock>,
}

impl ServerGuard {
    pub async fn ensure(root: &Path, binary: &Path, take_over: bool) -> Result<Self> {
        fs::create_dir_all(root.join("run"))?;
        // Shared discovery is serialized by the clients lock (held for our
        // whole life) plus a short start/stop mutex.
        let clients = FileLock {
            file: open_lock(root, "acp-clients.lock")?,
        };
        flock(&clients.file, libc::LOCK_SH)?;
        let start = lock_exclusive(root, "acp-start.lock")?;
        let service_owned = is_service_owned(root);
        debug_log(format!(
            "[lifecycle] ensure root={} healthy={} service={}",
            root.display(),
            is_healthy(root),
            service_owned
        ));
        if !is_healthy(root) && !credentials_available(root) {
            let instance = std::env::var("MULTI_INSTANCE")
                .ok()
                .filter(|value| is_our_instance(Some(value)))
                .unwrap_or_else(|| "this root".to_string());
            bail!(
                "zcode-server at {} has no credentials for {}. Log in once in the same \
                 instance first, or configure a provider/API key.",
                root.display(),
                instance
            );
        }
        let mut owned = false;
        let mut supervisor_pid = None;
        if is_healthy(root) && !service_owned {
            // Adopt an orphaned on-demand server: if no other bridge holds the
            // shared lock, our last-exit path will clean it up.
            if let Some(owner) = read_owner(root) {
                if owner.mode == "ondemand" {
                    owned = true;
                    supervisor_pid = Some(owner.supervisor_pid);
                }
            }
        }
        if !is_healthy(root) {
            if service_owned && !take_over {
                let unit = service_descriptor(root)
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "the desktop-managed zcode-server".to_string());
                bail!(
                    "zcode-server at {} is managed by the desktop ({unit}) but is not running. \
                     Start it there, or pass --take-over to use this root anyway.",
                    root.display()
                );
            }
            supervisor_pid = Some(spawn_server(root, binary).await?);
            owned = true;
            write_owner(root, "ondemand", supervisor_pid.unwrap())?;
            // The reaper is only needed for the shared/on-demand lifecycle.
            spawn_reaper(root)?;
        }
        drop(start);
        Ok(Self {
            root: root.to_path_buf(),
            binary: binary.to_path_buf(),
            owned,
            service_owned,
            supervisor_pid,
            clients_lock: Some(clients),
        })
    }

    /// Performs the last-client shutdown, if this guard owns the server.
    pub async fn shutdown(&mut self) {
        // Release our shared claim first; another wrapper may already be
        // waiting to take it.
        self.clients_lock.take();
        if !self.owned || self.service_owned {
            return;
        }
        let Some(last) = try_lock_exclusive(&self.root, "acp-clients.lock")
            .ok()
            .flatten()
        else {
            return;
        };
        let start = lock_exclusive(&self.root, "acp-start.lock").ok();
        let owner = read_owner(&self.root);
        let ondemand = owner
            .map(|record| record.mode == "ondemand")
            .unwrap_or(false);
        let busy = read_status(&self.root)
            .map(|status| status.running_task_count > 0)
            .unwrap_or(false);
        debug_log(format!(
            "[lifecycle] last-exit acquired root={} ondemand={} busy={}",
            self.root.display(),
            ondemand,
            busy
        ));
        if ondemand && !busy {
            match stop_server(&self.binary, &self.root, self.supervisor_pid).await {
                Ok(()) => {
                    debug_log(format!("[lifecycle] stopped {}", self.root.display()));
                    remove_owner(&self.root);
                }
                Err(error) => debug_log(format!("[lifecycle] stop failed: {error}")),
            }
        }
        drop(start);
        drop(last);
    }
}

fn credential_secret(root: &Path) -> Option<PathBuf> {
    let server_secret = root.join("credentials/credential-secret");
    if server_secret.is_file() {
        return Some(server_secret);
    }
    let data_base = if root.ends_with(".zcode/server") {
        root.parent().and_then(Path::parent).unwrap_or(root)
    } else {
        root
    };
    let shared_secret = data_base.join(".zcode/v2/credential-secret");
    shared_secret.is_file().then_some(shared_secret)
}

fn credentials_available(root: &Path) -> bool {
    if root.join("credentials/credentials.json").is_file() {
        return true;
    }
    let data_base = if root.ends_with(".zcode/server") {
        root.parent().and_then(Path::parent).unwrap_or(root)
    } else {
        root
    };
    data_base.join(".zcode/v2/credentials.json").is_file()
}

fn spawn_server_process(root: &Path, binary: &Path) -> Result<Child> {
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("run/acp-server.log"))?;
    let log_err = log.try_clone()?;
    let mut command = Command::new(binary);
    if std::env::var_os("ZCODE_CREDENTIAL_SECRET_FILE").is_none()
        && std::env::var_os("ZCODE_CREDENTIAL_SECRET").is_none()
    {
        if let Some(secret) = credential_secret(root) {
            command.env("ZCODE_CREDENTIAL_SECRET_FILE", secret);
        }
    }
    command
        .args(["serve", "--supervisor", "--server-root"])
        .arg(root)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err));
    unsafe {
        command.pre_exec(move || {
            // Own session/process group so the whole supervisor+core tree can
            // be signalled together.
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command
        .spawn()
        .with_context(|| format!("failed to start {}", binary.display()))
}

async fn spawn_server(root: &Path, binary: &Path) -> Result<u32> {
    let mut child = spawn_server_process(root, binary)?;
    let pid = child.id();
    wait_ready(root, Some(&mut child)).await?;
    // The supervisor keeps running; detach our handle. It is reaped by init.
    std::mem::forget(child);
    Ok(pid)
}

async fn wait_ready(root: &Path, mut child: Option<&mut Child>) -> Result<()> {
    let started = Instant::now();
    loop {
        if is_healthy(root) {
            return Ok(());
        }
        if let Some(child) = child.as_deref_mut() {
            if let Ok(Some(status)) = child.try_wait() {
                let log = read_log_tail(root, 20);
                bail!("zcode-server exited during startup ({status}). Log tail:\n{log}");
            }
        }
        if started.elapsed() > Duration::from_secs(60) {
            let log = read_log_tail(root, 20);
            bail!("zcode-server did not become ready in 60s. Log tail:\n{log}");
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
}

fn read_log_tail(root: &Path, lines: usize) -> String {
    let Ok(text) = fs::read_to_string(root.join("run/acp-server.log")) else {
        return "<no log>".to_string();
    };
    let mut tail: Vec<&str> = text.lines().rev().take(lines).collect();
    tail.reverse();
    tail.join("\n")
}

pub async fn stop_server(binary: &Path, root: &Path, supervisor_pid: Option<u32>) -> Result<()> {
    let status = Command::new(binary)
        .args(["stop", "--server-root"])
        .arg(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    if status.map(|s| s.success()).unwrap_or(false) {
        return Ok(());
    }
    if let Some(pid) = supervisor_pid {
        // The CLI's stop failed (stale lock, different build). Signal the
        // whole supervisor group, then wait for the lock to clear.
        unsafe {
            libc::kill(-(pid as i32), libc::SIGTERM);
        }
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(5) {
            if read_status(root).map(|s| !s.is_ready()).unwrap_or(true) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        unsafe {
            libc::kill(-(pid as i32), libc::SIGKILL);
        }
    }
    if read_status(root)
        .map(|status| !status.is_ready())
        .unwrap_or(true)
    {
        write_stopped_status(root);
    }
    Ok(())
}

fn write_stopped_status(root: &Path) {
    let path = root.join("run/status.json");
    let mut value = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .unwrap_or_else(|| json!({}));
    if let Some(record) = value.as_object_mut() {
        record.insert("state".into(), json!("stopped"));
        record.insert("pid".into(), Value::Null);
        record.insert("port".into(), Value::Null);
        record.insert("runningTaskCount".into(), json!(0));
        record.insert(
            "updatedAt".into(),
            json!(chrono::Utc::now().timestamp_millis()),
        );
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, serde_json::to_vec(&value).unwrap_or_default()).is_ok() {
            let _ = fs::rename(tmp, path);
        }
    }
}

fn spawn_reaper(root: &Path) -> Result<()> {
    let exe = std::env::current_exe()?;
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("run/acp-reaper.log"))?;
    let log_err = log.try_clone()?;
    let mut command = Command::new(exe);
    command
        .args(["reaper", "--server-root"])
        .arg(root)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err));
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let _ = command.spawn()?;
    Ok(())
}

/// `zcode-acp-native reaper` — exits once it has stopped an abandoned
/// on-demand server. Holds no shared claim, so a live ACP client blocks it.
fn ensure_login_credentials(root: &Path) -> Result<()> {
    let dir = root.join("credentials");
    fs::create_dir_all(&dir)?;
    let credentials = dir.join("credentials.json");
    if !credentials.exists() {
        fs::write(&credentials, b"{}")?;
        fs::set_permissions(&credentials, fs::Permissions::from_mode(0o600))?;
    }
    let secret = dir.join("credential-secret");
    if !secret.exists() {
        let secret_value = format!("{}{}", Uuid::new_v4(), Uuid::new_v4());
        fs::write(&secret, secret_value)?;
        fs::set_permissions(&secret, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// Sign in through zcode-server's own OAuth service. The resulting tokens are
/// written by the server into this root's credential store, encrypted with the
/// local credential-secret, so the ACP bridge can use them headlessly.
pub async fn login(root: &Path, binary: &Path, provider: Option<&str>) -> Result<()> {
    ensure_login_credentials(root)?;
    let mut guard = ServerGuard::ensure(root, binary, false).await?;
    let status = read_status(root)
        .ok_or_else(|| anyhow::anyhow!("zcode-server status is missing after startup"))?;
    if !status.is_ready() {
        bail!("zcode-server is not ready (state={})", status.state);
    }
    let token =
        read_token(root).ok_or_else(|| anyhow::anyhow!("zcode-server ingress token is missing"))?;
    let host = if status.host.is_empty() {
        "127.0.0.1"
    } else {
        status.host.as_str()
    };
    let (client, _events) = ZcodeClient::connect(host, status.port, &token).await?;

    let providers = client
        .call("oauth", "getProviders", vec![], Duration::from_secs(30))
        .await?;
    let Some(provider) = provider else {
        println!("{}", serde_json::to_string_pretty(&providers)?);
        println!("\nChoose one with --provider <id>, e.g. --provider zai_cn");
        guard.shutdown().await;
        return Ok(());
    };

    let started = client
        .call(
            "oauth",
            "startOAuth",
            vec![json!(provider)],
            Duration::from_secs(30),
        )
        .await?;
    let url = started
        .get("authorizeUrl")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow::anyhow!("startOAuth returned no authorizeUrl"))?;
    println!(
        "Open this URL to sign in:
{url}"
    );
    let _ = Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    let deadline = Instant::now() + Duration::from_secs(300);
    loop {
        if Instant::now() > deadline {
            bail!("OAuth flow timed out after 300 seconds");
        }
        match client
            .call("oauth", "pollPendingOAuth", vec![], Duration::from_secs(30))
            .await
        {
            Ok(result) if result.is_null() => {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Ok(result) => {
                println!("Sign-in result: {}", serde_json::to_string(&result)?);
                break;
            }
            Err(error) if error.message.contains("expired") => {
                bail!("OAuth flow expired: {}", error.message);
            }
            Err(error) => bail!("OAuth poll failed: {}", error.message),
        }
    }
    guard.shutdown().await;
    Ok(())
}

pub async fn run_reaper(root: &Path, binary: &Path) -> Result<()> {
    debug_log(format!("[reaper] watching {}", root.display()));
    loop {
        if let Some(_lock) = try_lock_exclusive(root, "acp-clients.lock")? {
            debug_log(format!("[reaper] acquired lock {}", root.display()));
            let owner = read_owner(root);
            let ondemand = owner
                .as_ref()
                .map(|record| record.mode == "ondemand")
                .unwrap_or(false);
            if !ondemand {
                return Ok(());
            }
            let status = read_status(root);
            if status
                .as_ref()
                .map(|s| s.running_task_count > 0)
                .unwrap_or(false)
            {
                tokio::time::sleep(Duration::from_secs(30)).await;
                continue;
            }
            let pid = owner
                .and_then(|record| (record.supervisor_pid != 0).then_some(record.supervisor_pid));
            stop_server(binary, root, pid).await?;
            remove_owner(root);
            debug_log(format!("[reaper] stopped {}", root.display()));
            return Ok(());
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
