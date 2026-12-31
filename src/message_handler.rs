use sqlx::SqlitePool;
use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::{
    OneShotTx, Rx, Tx,
    alarm_schedule::AlarmSchedule,
    app_env::AppEnv,
    app_error::AppError,
    light::{LightControl, LightMsg},
    ws::{self, ConnectionTask, WSSender},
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
    SendLEDStatus(Option<String>),
    SetLED(bool, Option<String>),
    StartAlarm,
    ToSend((Response, Option<bool>, Option<String>)),
    WsClose,
    WsConnected,
}

#[derive(Debug)]
pub struct MessageHandler {
    alarm_schedule: AlarmSchedule,
    connection: ConnectionTask,
    light_tx: Tx<LightMsg>,
    rx: Rx<Msg>,
    sqlite: SqlitePool,
    ws_sender: WSSender,
}

impl MessageHandler {
    /// Send a status update, will be spawned in own thread before sending back to message handler here
    fn send_status(&self, unique: Option<String>) {
        let ws_sender = self.ws_sender.clone();
        tokio::spawn(async move {
            ws_sender.send_status(unique).await;
        });
    }

    /// Send a LED update, will be spawned in own thread before sending back to message handler here
    fn send_led_status(&self, unique: Option<String>) {
        let ws_sender = self.ws_sender.clone();
        tokio::spawn(async move {
            ws_sender.send_led_status(unique).await;
        });
    }

    /// Start the message handler
    pub async fn start(&mut self) -> Result<(), AppError> {
        self.alarm_schedule.start_alarm_thread(&self.sqlite).await?;

        // Turn the light off at start
        self.light_tx.send(LightMsg::Off).await.ok();

        // One worker handles received commands in order, separate from this message loop.
        let (worker_tx, mut worker_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let ws_sender = self.ws_sender.clone();
        tokio::spawn(async move {
            while let Some(message) = worker_rx.recv().await {
                ws_sender.on_text(message).await;
            }
        });

        while let Ok(msg) = self.rx.recv().await {
            match msg {
                Msg::Exit => {
                    self.light_tx.send(LightMsg::Exit).await.ok();
                    self.connection.exit().await;
                }
                Msg::GetLEDStatus(sender) => {
                    self.light_tx.send(LightMsg::Get(sender)).await.ok();
                }
                Msg::Ping => {
                    self.connection.ping();
                }
                Msg::Received(msg) => {
                    worker_tx.send(msg).ok();
                }
                Msg::ResetAlarmLoop => {
                    self.alarm_schedule.start_alarm_thread(&self.sqlite).await?;
                    self.send_status(None);
                }

                Msg::SendLEDStatus(unique) => self.send_led_status(unique),
                Msg::SetLED(status, unique) => {
                    self.light_tx
                        .send(LightMsg::Toggle(status, unique))
                        .await
                        .ok();
                }
                Msg::StartAlarm => {
                    self.light_tx.send(LightMsg::Alarm).await.ok();
                }
                Msg::ToSend((response, cache, unique)) => {
                    self.connection.send(response, cache, unique).await;
                }
                Msg::WsClose => {
                    self.connection.reconnect();
                }
                Msg::WsConnected => {
                    self.ws_sender.on_connection();
                    self.send_status(None);
                    self.send_led_status(None);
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
            sqlite,
            ws_sender,
        }
    }
}
