//! A WebSocket+TLS client based on `async-tungstenite`.

use std::sync::Arc;

use async_tungstenite::{
    tokio::{connect_async_with_tls_connector, ClientStream},
    tungstenite::client::IntoClientRequest,
    WebSocketStream,
};
use futures::{Sink, Stream};
use futures_util::StreamExt as _;
use rustls_platform_verifier::ConfigVerifierExt;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

use crate::WebsocketMessage;

pub use async_tungstenite::tungstenite::Message;

pub struct WebSocket(WebSocketStream<ClientStream<TcpStream>>);

static CLIENT_CONFIG: std::sync::LazyLock<Result<Arc<rustls::ClientConfig>, rustls::Error>> =
    std::sync::LazyLock::new(|| Ok(Arc::new(rustls::ClientConfig::with_platform_verifier()?)));

/// Connects to a WebSocket address (optionally secured by TLS).
pub async fn connect(request: impl IntoClientRequest + Unpin) -> anyhow::Result<WebSocket> {
    let request = request.into_client_request()?;
    let tls_connector = Some(TlsConnector::from(CLIENT_CONFIG.clone()?));

    let stream = connect_async_with_tls_connector(request, tls_connector)
        .await?
        .0;
    Ok(WebSocket(stream))
}

impl WebSocket {
    pub async fn split(
        self,
    ) -> (
        impl Sink<Message, Error = Error>,
        impl Stream<Item = Result<Message, Error>>,
    ) {
        self.0.split()
    }
}

pub type Error = async_tungstenite::tungstenite::Error;

impl WebsocketMessage for Message {
    fn new_binary(bytes: Vec<u8>) -> Self {
        Self::Binary(bytes)
    }

    fn binary(&self) -> Option<&[u8]> {
        match self {
            Message::Binary(bytes) => Some(bytes.as_ref()),
            _ => None,
        }
    }

    fn new_text(text: String) -> Self {
        Self::Text(text)
    }

    fn new(text: String) -> Self {
        Self::new_text(text)
    }

    fn text(&self) -> Option<&str> {
        match self {
            Message::Text(text) => Some(text),
            _ => None,
        }
    }
}
