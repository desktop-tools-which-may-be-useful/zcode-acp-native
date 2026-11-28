//! Local WebSocket RPC to zcode-server.
//!
//! Wire shape (verified against 4.0.0):
//!   request  `[100, id, channel, method]` + VQL array of positional args
//!   success  `[201, id]` + data
//!   error    `[202, id]` + {message, code, …} / `[203, id]` + raw
//!   listen   `[102, id, channel, event]` + event arg (NOT an array)
//!   push     `[204, id]` + data / `[205, id]` + error
//!   cancel   `[103, id]`

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::sync::{mpsc, oneshot, Mutex as AsyncMutex};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

use crate::vql;

#[derive(Debug, Clone)]
pub struct RpcError {
    pub message: String,
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for RpcError {}

#[derive(Debug)]
pub enum Event {
    Data { listen_id: u64, value: Value },
    Error { listen_id: u64, value: Value },
    Closed,
}

type PendingMap = Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, RpcError>>>>>;
type Socket = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
type Sink = futures_util::stream::SplitSink<Socket, Message>;

pub struct ZcodeClient {
    sink: AsyncMutex<Sink>,
    pending: PendingMap,
    next_id: AtomicU64,
}

impl ZcodeClient {
    pub async fn connect(
        host: &str,
        port: u16,
        token: &str,
    ) -> Result<(Arc<Self>, mpsc::UnboundedReceiver<Event>)> {
        let url = format!("ws://{host}:{port}/ws");
        let mut request = url.clone().into_client_request()?;
        let header =
            HeaderValue::from_str(&format!("Bearer {token}")).context("invalid ingress token")?;
        request.headers_mut().insert(
            tokio_tungstenite::tungstenite::http::header::AUTHORIZATION,
            header,
        );
        let (socket, _) = connect_async(request)
            .await
            .with_context(|| format!("failed to connect to {url}"))?;
        let (sink, mut stream) = socket.split();
        let pending: PendingMap = Arc::new(Mutex::new(HashMap::new()));
        let (events_tx, events_rx) = mpsc::unbounded_channel();

        let pending_reader = Arc::clone(&pending);
        let events_reader = events_tx.clone();
        tokio::spawn(async move {
            let mut buffer: Vec<u8> = Vec::new();
            while let Some(message) = stream.next().await {
                match message {
                    Ok(Message::Binary(bytes)) => {
                        buffer.extend_from_slice(&bytes);
                        for frame in vql::drain_frames(&mut buffer) {
                            let Ok(values) = vql::decode_values(&frame.body) else {
                                continue;
                            };
                            let Some(header) = values.first().and_then(Value::as_array) else {
                                continue;
                            };
                            let Some(kind) = header.first().and_then(Value::as_u64) else {
                                continue;
                            };
                            let id = header.get(1).and_then(Value::as_u64).unwrap_or(0);
                            match kind {
                                201 => {
                                    if let Some(sender) = pending_reader.lock().unwrap().remove(&id)
                                    {
                                        let _ = sender.send(Ok(values
                                            .get(1)
                                            .cloned()
                                            .unwrap_or(Value::Null)));
                                    }
                                }
                                202 => {
                                    let payload = values.get(1).cloned().unwrap_or(Value::Null);
                                    let error = RpcError {
                                        message: payload
                                            .get("message")
                                            .and_then(Value::as_str)
                                            .unwrap_or("request failed")
                                            .to_string(),
                                    };
                                    if let Some(sender) = pending_reader.lock().unwrap().remove(&id)
                                    {
                                        let _ = sender.send(Err(error));
                                    }
                                }
                                203 => {
                                    let payload = values.get(1).cloned().unwrap_or(Value::Null);
                                    if let Some(sender) = pending_reader.lock().unwrap().remove(&id)
                                    {
                                        let _ = sender.send(Err(RpcError {
                                            message: payload.to_string(),
                                        }));
                                    }
                                }
                                204 => {
                                    let _ = events_reader.send(Event::Data {
                                        listen_id: id,
                                        value: values.get(1).cloned().unwrap_or(Value::Null),
                                    });
                                }
                                205 => {
                                    let _ = events_reader.send(Event::Error {
                                        listen_id: id,
                                        value: values.get(1).cloned().unwrap_or(Value::Null),
                                    });
                                }
                                _ => {}
                            }
                        }
                    }
                    Ok(Message::Close(_)) | Err(_) => break,
                    _ => {}
                }
            }
            for (_, sender) in pending_reader.lock().unwrap().drain() {
                let _ = sender.send(Err(RpcError {
                    message: "zcode-server connection closed".into(),
                }));
            }
            let _ = events_reader.send(Event::Closed);
        });

        Ok((
            Arc::new(Self {
                sink: AsyncMutex::new(sink),
                pending,
                next_id: AtomicU64::new(1),
            }),
            events_rx,
        ))
    }

    fn next_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    pub async fn call(
        &self,
        channel: &str,
        method: &str,
        args: Vec<Value>,
        timeout: Duration,
    ) -> Result<Value, RpcError> {
        let id = self.next_id();
        let header = json!([100, id, channel, method]);
        let body = [vql::encode(&header), vql::encode(&Value::Array(args))].concat();
        let (sender, receiver) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, sender);
        {
            let mut sink = self.sink.lock().await;
            if let Err(error) = sink.send(Message::Binary(vql::frame(&body).into())).await {
                self.pending.lock().unwrap().remove(&id);
                return Err(RpcError {
                    message: format!("write failed: {error}"),
                });
            }
        }
        match tokio::time::timeout(timeout, receiver).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(RpcError {
                message: "request cancelled".into(),
            }),
            Err(_) => {
                self.pending.lock().unwrap().remove(&id);
                Err(RpcError {
                    message: "timeout".into(),
                })
            }
        }
    }

    pub async fn listen(&self, channel: &str, event: &str, arg: Value) -> Result<u64, RpcError> {
        let id = self.next_id();
        let body = [
            vql::encode(&json!([102, id, channel, event])),
            vql::encode(&arg),
        ]
        .concat();
        let mut sink = self.sink.lock().await;
        sink.send(Message::Binary(vql::frame(&body).into()))
            .await
            .map_err(|error| RpcError {
                message: format!("listen failed: {error}"),
            })?;
        Ok(id)
    }

    pub async fn unsubscribe(&self, id: u64) {
        let body = vql::encode(&json!([103, id]));
        let mut sink = self.sink.lock().await;
        let _ = sink.send(Message::Binary(vql::frame(&body).into())).await;
    }
}
