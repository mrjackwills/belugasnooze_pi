use sqlx::SqlitePool;
use std::{
    process,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use crate::message_handler::Msg;
use crate::sysinfo::SysInfo;
use crate::ws_messages::{MessageValues, ParsedMessage, PiStatus, Response, unix_timestamp};
use crate::{C, Tx};
use crate::{
    app_env::AppEnv,
    db::{ModelAlarm, ModelTimezone},
    ws_messages::to_struct,
};

#[derive(Debug, Clone)]
pub struct WSSender {
    app_envs: AppEnv,
    connected_at: Arc<AtomicU64>,
    sqlite: SqlitePool,
    tx: Tx<Msg>,
}

impl WSSender {
    pub fn new(app_envs: &AppEnv, sqlite: &SqlitePool, tx: &Tx<Msg>) -> Self {
        Self {
            app_envs: C!(app_envs),
            connected_at: Arc::new(AtomicU64::new(0)),
            sqlite: C!(sqlite),
            tx: C!(tx),
        }
    }

    /// Update the connected timestamp in shared state.
    pub fn on_connection(&self) {
        self.connected_at
            .store(unix_timestamp(), Ordering::Relaxed);
    }

    fn connected_for(&self) -> u64 {
        let connected_at = self.connected_at.load(Ordering::Relaxed);
        if connected_at == 0 {
            return 0;
        }
        unix_timestamp().saturating_sub(connected_at)
    }

    /// Handle text message, in this program they will all be json text
    pub async fn on_text(&self, message: String) {
        if let Some(data) = to_struct(&message) {
            match data {
                MessageValues::Invalid(error) => tracing::error!("invalid::{error:?}"),
                MessageValues::Valid { message, unique } => match message {
                    ParsedMessage::DeleteAll => self.delete_all(unique).await,
                    ParsedMessage::DeleteOne(id) => self.delete_one(id.alarm_id, unique).await,
                    ParsedMessage::LedStatus => self.send_led_status(unique).await,
                    ParsedMessage::Restart => self.restart().await,
                    ParsedMessage::TimeZone(timezone) => {
                        self.time_zone(timezone.zone, unique).await;
                    }
                    ParsedMessage::AddAlarm(data) => {
                        self.add_alarm(data.days, data.hour, data.minute, unique)
                            .await;
                    }
                    ParsedMessage::Light { status } => self.toggle_light(status, unique).await,
                    ParsedMessage::Status => self.send_status(unique).await,
                },
            }
        }
    }

    /// Get the current value of the light bool
    async fn get_light_value(&self) -> bool {
        let (t, r) = crossfire::oneshot::oneshot();
        self.tx.send(Msg::GetLEDStatus(t)).await.ok();
        r.recv_async_with_timer(tokio::time::sleep(std::time::Duration::from_secs(1)))
            .await
            .unwrap_or_default()
    }

    /// Validate alarm fields before any database write.
    fn validate_alarm(day: &[u8], hour: u8, minute: u8) -> Result<(), String> {
        if day.is_empty() {
            return Err(String::from("too few days"));
        }
        if day.len() > 7 {
            return Err(String::from("too many days"));
        }
        if hour > 23 {
            return Err(format!("hour {hour} not in range 0..=23"));
        }
        if minute > 59 {
            return Err(format!("minute {minute} not in range 0..=59"));
        }
        let mut seen = std::collections::HashSet::with_capacity(day.len());
        for value in day {
            if *value > 6 {
                return Err(format!("day {value} not in range 0..=6"));
            }
            if !seen.insert(*value) {
                return Err(format!("duplicate day {value}"));
            }
        }
        Ok(())
    }

    /// Add a new alarm to database, and update alarm_schedule alarm vector
    async fn add_alarm(&self, day: Vec<u8>, hour: u8, minute: u8, unique: Option<String>) {
        if let Err(reason) = Self::validate_alarm(&day, hour, minute) {
            self.send_error(reason, unique).await;
            return;
        }
        let values = day
            .into_iter()
            .map(|value| (value, hour, minute))
            .collect::<Vec<_>>();
        match ModelAlarm::add_many(&self.sqlite, &values).await {
            Ok(_) => {
                self.update_loop().await;
                self.send_status(unique).await;
            }
            Err(e) => {
                tracing::error!("add_alarm::{e}");
                self.send_error(e.to_string(), unique).await;
            }
        }
    }

    /// Send an explicit error response
    async fn send_error(&self, reason: String, unique: Option<String>) {
        self.send_ws_response(Response::Error(reason), None, unique)
            .await;
    }

    /// Delete all alarms in database, and update alarm_schedule alarm vector
    /// If the alarm sequence has started, and you delete all alarms, the light is still on
    /// Would need to set the light status to false, but that could also set the light off if on not during an alarm sequence
    async fn delete_all(&self, unique: Option<String>) {
        match ModelAlarm::delete_all(&self.sqlite).await {
            Ok(()) => {
                self.update_loop().await;
                self.send_status(unique).await;
            }
            Err(e) => {
                tracing::error!("delete_all::{e}");
                self.send_error(e.to_string(), unique).await;
            }
        }
    }

    /// Delete from database a given alarm, by id, and also remove from alarm_schedule alarm vector
    async fn delete_one(&self, id: i64, unique: Option<String>) {
        match ModelAlarm::delete(&self.sqlite, id).await {
            Ok(()) => {
                self.update_loop().await;
                self.send_status(unique).await;
            }
            Err(e) => {
                tracing::error!("delete_one::{e}");
                self.send_error(e.to_string(), unique).await;
            }
        }
    }

    /// This also needs to be send from alarm sequencer
    /// return true if led light is currently turned on
    pub async fn send_led_status(&self, unique: Option<String>) {
        self.send_ws_response(
            Response::LedStatus {
                status: self.get_light_value().await,
            },
            None,
            unique,
        )
        .await;
    }

    /// Force quit program, assumes running in an auto-restart container, or systemd, in order to start again immediately
    async fn restart(&self) {
        self.close().await;
        process::exit(0);
    }

    /// Change the timezone in database to new given database,
    /// also update timezone in alarm scheduler
    async fn time_zone(&self, zone: String, unique: Option<String>) {
        if let Ok(z) = jiff::tz::TimeZone::get(&zone) {
            match ModelTimezone::update(&self.sqlite, &z).await {
                Err(e) => {
                    tracing::error!("{e}");
                }
                _ => {
                    self.update_loop().await;
                }
            }
            self.send_status(unique).await;
        }
    }

    /// turn light either on or off
    async fn toggle_light(&self, status: bool, unique: Option<String>) {
        self.tx.send(Msg::SetLED(status, unique)).await.ok();
    }

    /// Send a message to restar the alarm loop, used when alarms added or deleted
    async fn update_loop(&self) {
        self.tx.send(Msg::ResetAlarmLoop).await.ok();
    }

    /// Send a message to the socket
    /// cache could just be Option<()>, and if some then send true?
    async fn send_ws_response(
        &self,
        response: Response,
        cache: Option<bool>,
        unique: Option<String>,
    ) {
        match self.tx.send(Msg::ToSend((response, cache, unique))).await {
            Ok(()) => (),
            Err(e) => {
                tracing::error!("{e}");
                process::exit(1);
            }
        }
    }

    /// Generate, and send, pi information
    pub async fn send_status(&self, unique: Option<String>) {
        let (info, alarms) = tokio::join!(
            SysInfo::new(&self.sqlite, &self.app_envs),
            ModelAlarm::get_all(&self.sqlite)
        );
        let info = PiStatus::new(info, alarms.unwrap_or_default(), self.connected_for());
        let cache = unique.is_none().then_some(true);
        self.send_ws_response(Response::Status(info), cache, unique)
            .await;
    }

    /// Send a message to close the socket
    pub async fn close(&self) {
        self.tx.send(Msg::WsClose).await.ok();
    }
}
