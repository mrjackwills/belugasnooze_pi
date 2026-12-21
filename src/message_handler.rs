use sqlx::SqlitePool;
use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::{
    OneShotTx, Rx, Tx,
    alarm_schedule::AlarmSchedule,
    app_env::AppEnv,
    app_error::AppError,
    light::{LightControl, LightMsg},
    ws::{self, ConnectionTask, Socket, WSSender},
    ws_messages::Response,
};

pub type WsStream = WebSocketStream<MaybeTlsStream<TcpStream>>;
pub type WSReader =
    futures_util::stream::SplitStream<Box<WebSocketStream<MaybeTlsStream<TcpStream>>>>;
pub type WSWriter = futures_util::stream::SplitSink<
    Box<WebSocketStream<MaybeTlsStream<TcpStream>>>,
    tokio_tungstenite::tungstenite::Message,
>;

pub enum Msg {
    Exit,
    GetLEDStatus(OneShotTx<bool>),
    Ping,
    Received(String),
    ResetAlarmLoop,
    SendLEDStatus,
    SetLED(bool),
    StartAlarm,
    ToSend((Response, Option<bool>)),
    WsClose,
    WsConnected(Box<WsStream>),
}

#[derive(Debug)]
pub struct MessageHandler {
    alarm_schedule: AlarmSchedule,
    connection: ConnectionTask,
    light_tx: Tx<LightMsg>,
    rx: Rx<Msg>,
    socket: Option<Socket>,
    sqlite: SqlitePool,
    tx: Tx<Msg>,
    ws_sender: WSSender,
}

impl MessageHandler {
    /// Send a status update, will be spawned in own thread before sending back to message handler here
    fn send_status(&self) {
        let ws_sender = self.ws_sender.clone();
        tokio::spawn(async move {
            ws_sender.send_status().await;
        });
    }

    /// Send a LED update, will be spawned in own thread before sending back to message handler here
    fn send_led_status(&self) {
        let ws_sender = self.ws_sender.clone();
        tokio::spawn(async move {
            ws_sender.send_led_status().await;
        });
    }

    /// Start the message handler
    pub async fn start(&mut self) -> Result<(), AppError> {
        self.alarm_schedule.start_alarm_thread(&self.sqlite).await?;

        // Turn the light off at start
        self.light_tx.send(LightMsg::Off).await.ok();

        while let Ok(msg) = self.rx.recv().await {
            match msg {
                Msg::Exit => {
                    self.light_tx.send(LightMsg::Exit).await.ok();
                    if let Some(mut socket) = self.socket.take() {
                        tokio::spawn(async move {
                            socket.close().await;
                        });
                    }
                }
                Msg::GetLEDStatus(sender) => {
                    self.light_tx.send(LightMsg::Get(sender)).await.ok();
                }
                Msg::Ping => {
                    if let Some(socket) = &mut self.socket {
                        socket.on_ping(&self.tx);
                    }
                }
                Msg::Received(msg) => {
                    let ws_sender = self.ws_sender.clone();
                    tokio::spawn(async move {
                        ws_sender.on_text(msg).await;
                    });
                }
                Msg::ResetAlarmLoop => {
                    self.alarm_schedule.start_alarm_thread(&self.sqlite).await?;
                    self.send_status();
                }

                Msg::SendLEDStatus => self.send_led_status(),
                Msg::SetLED(status) => {
                    self.light_tx.send(LightMsg::Toggle(status)).await.ok();
                }
                Msg::StartAlarm => {
                    self.light_tx.send(LightMsg::Alarm).await.ok();
                }
                Msg::ToSend((response, cache)) => {
                    if let Some(socket) = &mut self.socket {
                        socket.send(response, cache).await;
                    } else {
                        tracing::warn!("cannot send WS message: no connection");
                    }
                }
                Msg::WsClose => {
                    if let Some(mut socket) = self.socket.take() {
                        tokio::spawn(async move {
                            socket.close().await;
                        });
                    }
                    self.connection.reconnect();
                }
                Msg::WsConnected(stream) => {
                    if let Some(mut socket) = self.socket.take() {
                        tokio::spawn(async move {
                            socket.close().await;
                        });
                    }
                    self.socket = Some(Socket::new(stream, &self.tx));
                    self.ws_sender.on_connection();
                    self.send_status();
                    self.send_led_status();
                }
            }
        }
        Ok(())
    }

    pub fn new(app_env: AppEnv, sqlite: SqlitePool, rx: Rx<Msg>, tx: Tx<Msg>) -> Self {
        let ws_sender = ws::WSSender::new(&app_env, &sqlite, &tx);
        let alarm_schedule = AlarmSchedule::new(&tx);
        let connection = ws::start_connection_task(app_env.clone(), tx.clone());

        Self {
            alarm_schedule,
            connection,
            light_tx: LightControl::init(&tx),
            rx,
            socket: None,
            sqlite,
            tx,
            ws_sender,
        }
    }
}
