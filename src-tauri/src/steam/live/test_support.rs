//! Mock CDP server helpers shared by the live Steam test modules.

use std::future::Future;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{WebSocketStream, accept_async};
use url::Url;

use super::discovery::CdpTarget;

pub(crate) type TestSocket = WebSocketStream<tokio::net::TcpStream>;

/// Starts a loopback WebSocket server that serves one connection at a time.
/// Connections are handled in order, matching the sequential live writes.
pub(crate) async fn target_with_server<F, Fut>(mut handler: F) -> (CdpTarget, JoinHandle<()>)
where
    F: FnMut(TestSocket) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
    let port = listener.local_addr().expect("address").port();
    let join = tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                return;
            };
            let Ok(socket) = accept_async(stream).await else {
                return;
            };
            handler(socket).await;
        }
    });
    let target = CdpTarget {
        title: "SharedJSContext".to_owned(),
        page_url: "https://steamloopback.host/routes/".to_owned(),
        websocket_url: Url::parse(&format!("ws://127.0.0.1:{port}/devtools/page/test"))
            .expect("url"),
    };

    (target, join)
}

/// Returns the next request id, or `None` after the client closes the socket.
pub(crate) async fn next_request_id(socket: &mut TestSocket) -> Option<u64> {
    let message = socket.next().await?.ok()?;
    let text = message.to_text().ok()?;
    let value: Value = serde_json::from_str(text).ok()?;
    value["id"].as_u64()
}

/// Sends a Runtime.evaluate result carrying `value`.
pub(crate) async fn respond_value(socket: &mut TestSocket, id: u64, value: Value) {
    socket
        .send(Message::Text(
            json!({"id": id, "result": {"result": {"type": "object", "value": value}}})
                .to_string()
                .into(),
        ))
        .await
        .expect("response");
}
