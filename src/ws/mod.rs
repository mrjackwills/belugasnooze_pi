mod connect;
mod connection_details;
mod socket;
mod ws_sender;

use std::{future::Future, pin::Pin, time::Duration};

use connect::ws_upgrade;
use tokio::sync::mpsc;

use crate::{
    Tx,
    app_env::AppEnv,
    app_error::AppError,
    message_handler::{Msg, WsStream},
};

pub use connection_details::ConnectionDetails;
pub use socket::Socket;
pub use ws_sender::WSSender;

/// Commands from the message handler to the connection task.
#[derive(Debug)]
pub enum ConnectionCommand {
    Exit,
    Ping,
    Reconnect,
    Send(crate::ws_messages::Response, Option<bool>, Option<String>),
}

/// Guard the reconnect state so duplicate close events cannot open two sockets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConnectionState {
    Reconnecting,
    Connected,
}

impl ConnectionState {
    /// Return true when a close event must start a reconnect.
    /// Close events during a reconnect attempt are ignored.
    const fn on_close(&mut self) -> bool {
        match self {
            Self::Connected => {
                *self = Self::Reconnecting;
                true
            }
            Self::Reconnecting => false,
        }
    }

    const fn on_connected(&mut self) {
        *self = Self::Connected;
    }
}

/// Wait for the reconnect delay, then try one WS connection.
async fn open_connection(app_envs: AppEnv, delay_ms: u64) -> Result<WsStream, AppError> {
    if delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    }
    ws_upgrade(&app_envs).await
}

/// Handle for the message handler to talk to the connection task.
#[derive(Debug)]
pub struct ConnectionTask(mpsc::Sender<ConnectionCommand>);

impl ConnectionTask {
    /// Ask for one connection attempt. Drop the request when one is already queued.
    pub fn reconnect(&self) {
        if let Err(e) = self.0.try_send(ConnectionCommand::Reconnect) {
            tracing::debug!("reconnect request dropped: {e}");
        }
    }

    /// Ask the connection task to reset the ping handler.
    pub fn ping(&self) {
        if let Err(e) = self.0.try_send(ConnectionCommand::Ping) {
            tracing::debug!("ping request dropped: {e}");
        }
    }

    /// Send a response through the socket owned by the connection task.
    pub async fn send(
        &self,
        response: crate::ws_messages::Response,
        cache: Option<bool>,
        unique: Option<String>,
    ) {
        if self
            .0
            .send(ConnectionCommand::Send(response, cache, unique))
            .await
            .is_err()
        {
            tracing::warn!("cannot send WS message: connection task stopped");
        }
    }

    /// Ask the connection task to close the socket and stop.
    pub async fn exit(&self) {
        self.0.send(ConnectionCommand::Exit).await.ok();
    }
}

type AttemptFuture = Pin<Box<dyn Future<Output = Result<WsStream, AppError>> + Send>>;

enum ConnectionEvent {
    Command(Option<ConnectionCommand>),
    Attempt(Box<Result<WsStream, AppError>>),
}

/// Start the connection task. This task owns the socket, connection details, and reconnect state.
pub fn start_connection_task(app_envs: AppEnv, tx: Tx<Msg>) -> ConnectionTask {
    let (request_tx, mut request_rx) = mpsc::channel::<ConnectionCommand>(64);
    tokio::spawn(async move {
        let mut connection_details = ConnectionDetails::new();
        let mut state = ConnectionState::Reconnecting;
        let mut socket: Option<Socket> = None;
        let mut attempt: Option<AttemptFuture> = None;

        loop {
            if state == ConnectionState::Reconnecting && attempt.is_none() {
                let delay_ms = connection_details.delay_ms();
                let app_envs = app_envs.clone();
                attempt = Some(Box::pin(open_connection(app_envs, delay_ms)));
            }

            let event = tokio::select! {
                biased;
                command = request_rx.recv() => ConnectionEvent::Command(command),
                result = async {
                    match attempt.as_mut() {
                        Some(future) => future.await,
                        None => std::future::pending().await,
                    }
                } => ConnectionEvent::Attempt(Box::new(result)),
            };

            match event {
                ConnectionEvent::Command(None | Some(ConnectionCommand::Exit)) => {
                    if let Some(mut old_socket) = socket.take() {
                        old_socket.close().await;
                    }
                    return;
                }
                ConnectionEvent::Command(Some(ConnectionCommand::Ping)) => {
                    if let Some(socket) = &mut socket {
                        socket.on_ping(&tx);
                    }
                }
                ConnectionEvent::Command(Some(ConnectionCommand::Reconnect)) => {
                    if state.on_close() {
                        // Close and await the old socket before any new attempt starts.
                        if let Some(mut old_socket) = socket.take() {
                            old_socket.close().await;
                        }
                        attempt = None;
                    } else {
                        tracing::debug!("ignore close event during reconnect attempt");
                    }
                }
                ConnectionEvent::Command(Some(ConnectionCommand::Send(
                    response,
                    cache,
                    unique,
                ))) => {
                    if let Some(socket) = &mut socket {
                        socket.send(response, cache, unique).await;
                    } else {
                        tracing::warn!("cannot send WS message: no connection");
                    }
                }
                ConnectionEvent::Attempt(result) => {
                    attempt = None;
                    match *result {
                        Ok(stream) => {
                            // Close and await the old socket before installing the new one.
                            if let Some(mut old_socket) = socket.take() {
                                old_socket.close().await;
                            }
                            connection_details.valid_connect();
                            state.on_connected();
                            socket = Some(Socket::new(Box::new(stream), &tx));
                            tracing::info!("connected in ws_upgrade match");
                            tx.send(Msg::WsConnected).await.ok();
                        }
                        Err(e) => {
                            tracing::error!("connection::{e}");
                            connection_details.fail_connect();
                            tx.send(Msg::WsClose).await.ok();
                        }
                    }
                }
            }
        }
    });
    ConnectionTask(request_tx)
}

#[cfg(test)]
#[expect(clippy::unwrap_used)]
mod tests {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        time::{Duration, SystemTime},
    };

    use futures_util::StreamExt;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    use super::*;
    use crate::{app_env::AppEnv, message_handler::Msg};

    async fn start_token_server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let mut data = Vec::new();
                    let mut buffer = [0_u8; 1024];
                    loop {
                        let Ok(read) = stream.read(&mut buffer).await else {
                            return;
                        };
                        if read == 0 {
                            break;
                        }
                        data.extend_from_slice(&buffer[..read]);
                        if let Some(pos) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                            let headers =
                                String::from_utf8_lossy(&data[..pos]).to_ascii_lowercase();
                            let length = headers
                                .lines()
                                .find_map(|line| line.strip_prefix("content-length:"))
                                .and_then(|value| value.trim().parse::<usize>().ok())
                                .unwrap_or(0);
                            if data.len() >= pos + 4 + length {
                                break;
                            }
                        }
                    }
                    let body = r#"{"response":"01ARZ3NDEKTSV4RRFFQ69G5FAV"}"#;
                    let response = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(response.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        format!("http://{addr}/token")
    }

    async fn start_ws_server() -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let accepted = Arc::new(AtomicUsize::new(0));
        let accepted_clone = Arc::clone(&accepted);
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let accepted = Arc::clone(&accepted_clone);
                tokio::spawn(async move {
                    let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else {
                        return;
                    };
                    accepted.fetch_add(1, Ordering::SeqCst);
                    while let Some(message) = socket.next().await {
                        match message {
                            Ok(message) if message.is_close() => {
                                let _ = socket.close(None).await;
                                break;
                            }
                            Ok(_) => {}
                            Err(_) => break,
                        }
                    }
                });
            }
        });
        (format!("ws://{addr}"), accepted)
    }

    fn test_app_env(token_address: String, ws_address: String) -> AppEnv {
        AppEnv {
            location_ip_address: String::new(),
            location_sqlite: String::new(),
            log_level: tracing::Level::ERROR,
            start_time: SystemTime::now(),
            timezone: jiff::tz::TimeZone::UTC,
            ws_address,
            ws_apikey: String::from("apikey"),
            ws_password: String::from("password"),
            ws_token_address: token_address,
        }
    }

    async fn wait_for_connected(rx: &mut crate::Rx<Msg>) {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Ok(Msg::WsConnected) = rx.recv().await {
                    break;
                }
            }
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn two_close_events_keep_one_socket() {
        let token_address = start_token_server().await;
        let (ws_address, accepted) = start_ws_server().await;
        let app_envs = test_app_env(token_address, ws_address);
        let (tx, mut rx) = crossfire::mpsc::bounded_async(64);
        let connection = start_connection_task(app_envs, tx);

        wait_for_connected(&mut rx).await;
        assert_eq!(accepted.load(Ordering::SeqCst), 1);

        // Send two close events in sequence. The second close event must be ignored.
        connection.reconnect();
        connection.reconnect();

        wait_for_connected(&mut rx).await;
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(accepted.load(Ordering::SeqCst), 2);

        connection.exit().await;
    }
}
