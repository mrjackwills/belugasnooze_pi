use futures_util::{SinkExt, StreamExt, TryStreamExt};
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;
use tokio_util::sync::CancellationToken;

use crate::{
    Tx,
    alarm_schedule::ONE_SECOND_AS_MS,
    message_handler::{Msg, WSReader, WSWriter, WsStream},
    sleep,
    ws_messages::{Response, StructuredResponse},
};

#[derive(Debug)]
pub struct Socket {
    writer: WSWriter,
    incoming_msg_token: CancellationToken,
    auto_close_token: CancellationToken,
    reader_handle: Option<JoinHandle<()>>,
}

impl Drop for Socket {
    fn drop(&mut self) {
        self.incoming_msg_token.cancel();
        self.auto_close_token.cancel();
        if let Some(handle) = self.reader_handle.take() {
            handle.abort();
        }
    }
}

impl Socket {
    /// Split the stream into reader and writer, and spawn threads for incoming messages & an autocloser
    pub fn new(stream: Box<WsStream>, tx: &Tx<Msg>) -> Self {
        let (writer, reader) = stream.split();
        let (incoming_msg_token, reader_handle) = Self::start_incoming_msg_thread(reader, tx);
        Self {
            incoming_msg_token,
            auto_close_token: Self::start_auto_close(tx),
            reader_handle: Some(reader_handle),
            writer,
        }
    }

    /// Send a message over the WebSocket
    pub async fn send(&mut self, response: Response, cache: Option<bool>, unique: Option<String>) {
        let structured = if unique.is_some() {
            StructuredResponse::data_with_unique(response, cache, unique)
        } else {
            StructuredResponse::data(response, cache)
        };
        match tokio::time::timeout(
            std::time::Duration::from_secs(5),
            self.writer.send(structured),
        )
        .await
        {
            Ok(x) => {
                if let Err(e) = x {
                    tracing::error!("{e}");
                }
            }
            Err(e) => {
                tracing::error!("WS sender timeout: {e}",)
            }
        }
    }

    /// Reset the ping handler thread
    pub fn on_ping(&mut self, tx: &Tx<Msg>) {
        self.auto_close_token.cancel();
        self.auto_close_token = Self::start_auto_close(tx);
    }

    /// Close the socket, cancel the reader task, and wait for the reader task to stop
    pub async fn close(&mut self) {
        self.auto_close_token.cancel();
        self.incoming_msg_token.cancel();
        if let Some(handle) = self.reader_handle.take()
            && let Err(e) = handle.await
        {
            tracing::debug!("WS reader task stopped: {e}");
        }
        tokio::time::timeout(std::time::Duration::from_secs(2), self.writer.close())
            .await
            .ok()
            .map(std::result::Result::ok);
    }

    /// Spawn a thread to handle incoming messages
    fn start_incoming_msg_thread(
        reader: WSReader,
        tx: &Tx<Msg>,
    ) -> (CancellationToken, JoinHandle<()>) {
        let tx = tx.clone();
        let token = CancellationToken::new();
        let t_token = token.clone();
        let handle = tokio::spawn(async move {
            t_token
                .run_until_cancelled(Self::message_recv(reader, tx))
                .await;
        });
        (token, handle)
    }

    /// Actually handle incoming WS messages
    async fn message_recv(mut reader: WSReader, tx: Tx<Msg>) {
        loop {
            match reader.try_next().await {
                Ok(Some(Message::Text(message))) => {
                    tx.send(Msg::Received(message.to_string())).await.ok();
                }
                Ok(Some(Message::Ping(_))) => {
                    tx.send(Msg::Ping).await.ok();
                }
                Ok(Some(Message::Close(_))) | Ok(None) => break,
                Ok(Some(_)) => tracing::info!("Unexpected WS message received"),
                Err(e) => {
                    tracing::error!("WS reader error: {e}");
                    break;
                }
            }
        }
        tx.send(Msg::WsClose).await.ok();
    }

    /// Spawn autoclose method
    fn start_auto_close(tx: &Tx<Msg>) -> CancellationToken {
        let tx = tx.clone();
        let token = CancellationToken::new();
        let t_token = token.clone();
        tokio::spawn(async move {
            t_token.run_until_cancelled(Self::sleep_then_send(tx)).await;
        });
        token
    }

    /// Method run in the autoclose thread
    async fn sleep_then_send(tx: Tx<Msg>) {
        sleep!(40 * ONE_SECOND_AS_MS);
        tx.send(Msg::WsClose).await.ok();
    }
}
