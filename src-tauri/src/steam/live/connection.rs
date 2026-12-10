//! One-shot CDP evaluation over a validated loopback WebSocket.
//!
//! Each operation opens a short-lived connection. That avoids stale sockets
//! after a Steam restart and keeps request correlation simple: the first
//! response carrying our id wins, everything else is ignored.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async_with_config};

use super::discovery::CdpTarget;
use super::errors::LiveError;
use super::protocol::{evaluate_request, extract_value, parse_message};

const MAX_CDP_MESSAGE_BYTES: usize = 8 * 1024 * 1024;

/// One scoped debugging connection for a sequence of evaluations.
///
/// Opening a connection is cheap but not free, and polling loops used to pay
/// the handshake cost on every attempt. A session reuses the socket while still
/// applying the same per-evaluation timeout and response correlation.
pub(crate) struct Session {
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
    next_id: u64,
}

impl Session {
    pub(crate) async fn open(target: &CdpTarget) -> Result<Self, LiveError> {
        let config = WebSocketConfig::default()
            .max_message_size(Some(MAX_CDP_MESSAGE_BYTES))
            .max_frame_size(Some(MAX_CDP_MESSAGE_BYTES));

        let (socket, _) =
            connect_async_with_config(target.websocket_url.as_str(), Some(config), true)
                .await
                .map_err(|error| {
                    LiveError::connection_failed(format!(
                        "Could not connect to Steam's debugging target: {error}"
                    ))
                })?;

        Ok(Self { socket, next_id: 1 })
    }

    pub(crate) async fn evaluate(
        &mut self,
        expression: &str,
        timeout: Duration,
    ) -> Result<Value, LiveError> {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let request = evaluate_request(id, expression)?;

        self.evaluate_encoded(request, id, timeout).await
    }

    async fn evaluate_encoded(
        &mut self,
        request: String,
        id: u64,
        timeout: Duration,
    ) -> Result<Value, LiveError> {
        tokio::time::timeout(timeout, self.evaluate_inner(request, id))
            .await
            .map_err(|_| LiveError::timeout())?
    }

    async fn evaluate_inner(&mut self, request: String, id: u64) -> Result<Value, LiveError> {
        self.socket
            .send(Message::Text(request.into()))
            .await
            .map_err(|error| {
                LiveError::connection_failed(format!(
                    "Could not send the request to Steam: {error}"
                ))
            })?;

        loop {
            let message = self
                .socket
                .next()
                .await
                .ok_or_else(|| {
                    LiveError::connection_failed("Steam closed the debugging connection.")
                })?
                .map_err(|error| {
                    LiveError::connection_failed(format!(
                        "The Steam debugging connection failed: {error}"
                    ))
                })?;

            match message {
                Message::Text(text) => {
                    if text.len() > MAX_CDP_MESSAGE_BYTES {
                        return Err(LiveError::response_too_large());
                    }
                    let message = parse_message(text.as_str())?;
                    if message.id == Some(id) {
                        return extract_value(message);
                    }
                }
                Message::Ping(payload) => {
                    self.socket
                        .send(Message::Pong(payload))
                        .await
                        .map_err(|error| {
                            LiveError::connection_failed(format!(
                                "Steam's debugging connection closed unexpectedly: {error}"
                            ))
                        })?;
                }
                Message::Close(_) => {
                    return Err(LiveError::connection_failed(
                        "Steam closed the debugging connection.",
                    ));
                }
                _ => {}
            }
        }
    }
}

pub async fn evaluate(
    target: &CdpTarget,
    expression: &str,
    timeout: Duration,
) -> Result<Value, LiveError> {
    // Validate and encode before connecting, matching the one-shot error
    // precedence: an oversized operation must not report a connection failure.
    let request = evaluate_request(1, expression)?;
    let mut session = Session::open(target).await?;
    session.next_id = 2;
    session.evaluate_encoded(request, 1, timeout).await
}

#[cfg(test)]
mod tests {
    use std::future::Future;

    use serde_json::json;
    use tokio::net::TcpListener;
    use tokio::task::JoinHandle;
    use tokio_tungstenite::WebSocketStream;
    use tokio_tungstenite::accept_async;
    use url::Url;

    use super::*;
    use crate::steam::live::discovery::CdpTarget;

    type TestSocket = WebSocketStream<tokio::net::TcpStream>;

    async fn target_with_server<F, Fut>(handler: F) -> (CdpTarget, JoinHandle<()>)
    where
        F: FnOnce(TestSocket) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send,
    {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let port = listener.local_addr().expect("address").port();
        let join = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("accept");
            let socket = accept_async(stream).await.expect("websocket");
            handler(socket).await;
        });
        let target = CdpTarget {
            title: "SharedJSContext".to_owned(),
            page_url: "https://steamloopback.host/routes/".to_owned(),
            websocket_url: Url::parse(&format!("ws://127.0.0.1:{port}/devtools/page/test"))
                .expect("url"),
        };

        (target, join)
    }

    async fn read_request_id(socket: &mut TestSocket) -> u64 {
        let message = socket
            .next()
            .await
            .expect("request")
            .expect("valid message");
        let text = message.to_text().expect("text request");
        let value: Value = serde_json::from_str(text).expect("json request");
        value["id"].as_u64().expect("request id")
    }

    #[tokio::test]
    async fn correlates_the_response_and_ignores_events() {
        let (target, join) = target_with_server(|mut socket| async move {
            let id = read_request_id(&mut socket).await;
            socket
                .send(Message::Text(
                    json!({"method":"Runtime.consoleAPICalled","params":{}})
                        .to_string()
                        .into(),
                ))
                .await
                .expect("event");
            socket
                .send(Message::Text(
                    json!({"id":id,"result":{"result":{"type":"object","value":{"ok":true}}}})
                        .to_string()
                        .into(),
                ))
                .await
                .expect("response");
        })
        .await;

        let value = evaluate(&target, "true", Duration::from_secs(1))
            .await
            .expect("evaluation");

        assert_eq!(value, json!({"ok": true}));
        join.await.expect("server task");
    }

    #[tokio::test]
    async fn ignores_a_response_for_another_request_id() {
        let (target, join) = target_with_server(|mut socket| async move {
            let id = read_request_id(&mut socket).await;
            socket
                .send(Message::Text(
                    json!({"id":id + 1,"result":{"result":{"value":"wrong"}}})
                        .to_string()
                        .into(),
                ))
                .await
                .expect("wrong response");
            socket
                .send(Message::Text(
                    json!({"id":id,"result":{"result":{"value":"right"}}})
                        .to_string()
                        .into(),
                ))
                .await
                .expect("correct response");
        })
        .await;

        let value = evaluate(&target, "true", Duration::from_secs(1))
            .await
            .expect("evaluation");

        assert_eq!(value, json!("right"));
        join.await.expect("server task");
    }

    #[tokio::test]
    async fn reuses_one_connection_for_a_sequence_of_evaluations() {
        let (target, join) = target_with_server(|mut socket| async move {
            for expected in 1_u64..=2 {
                let id = read_request_id(&mut socket).await;
                assert_eq!(id, expected);
                socket
                    .send(Message::Text(
                        json!({"id":id,"result":{"result":{"value":expected}}})
                            .to_string()
                            .into(),
                    ))
                    .await
                    .expect("response");
            }
        })
        .await;

        let mut session = Session::open(&target).await.expect("session");
        assert_eq!(
            session
                .evaluate("true", Duration::from_secs(1))
                .await
                .expect("first evaluation"),
            json!(1)
        );
        assert_eq!(
            session
                .evaluate("true", Duration::from_secs(1))
                .await
                .expect("second evaluation"),
            json!(2)
        );
        join.await.expect("server task");
    }

    #[tokio::test]
    async fn times_out_when_steam_does_not_answer() {
        let (target, join) = target_with_server(|mut socket| async move {
            let _ = read_request_id(&mut socket).await;
            tokio::time::sleep(Duration::from_secs(5)).await;
        })
        .await;

        let error = evaluate(&target, "true", Duration::from_millis(100))
            .await
            .expect_err("timeout");

        assert_eq!(error.code, "steam_timeout");
        join.abort();
    }

    #[tokio::test]
    async fn reports_a_closed_socket() {
        let (target, join) = target_with_server(|mut socket| async move {
            let _ = read_request_id(&mut socket).await;
            socket.close(None).await.expect("close");
        })
        .await;

        let error = evaluate(&target, "true", Duration::from_secs(1))
            .await
            .expect_err("closed");

        assert_eq!(error.code, "steam_connection_failed");
        assert!(error.message.contains("closed"));
        join.await.expect("server task");
    }
}
