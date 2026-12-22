use serde::{Deserialize, Serialize};
use tokio_tungstenite::tungstenite::Message;

use crate::{db::ModelAlarm, sysinfo::SysInfo};

/// Basic pi info
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PiStatus {
    pub alarms: Vec<ModelAlarm>,
    pub internal_ip: String,
    pub time_zone: String,
    pub uptime_app: u64,
    pub connected_for: u64,
    pub uptime: u64,
    pub version: String,
    pub timezones: Vec<String>,
    pub timestamp: u64,
}
/// Combined pi into and current set alarms
impl PiStatus {
    pub fn new(sysinfo: SysInfo, alarms: Vec<ModelAlarm>, connected_for: u64) -> Self {
        Self {
            alarms,
            internal_ip: sysinfo.internal_ip,
            time_zone: sysinfo.time_zone,
            uptime_app: sysinfo.uptime_app,
            uptime: sysinfo.uptime,
            connected_for,
            version: sysinfo.version,
            timezones: crate::db::ModelTimezone::available_timezones(),
            timestamp: unix_timestamp(),
        }
    }
}

/// Current UTC time in seconds since the Unix epoch.
pub fn unix_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}
/// Responses, either sent as is, or nested in StructuredResponse below
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case", tag = "name", content = "data")]
pub enum Response {
    Status(PiStatus),
    LedStatus { status: bool },
    Error(String),
}

/// These get sent to the websocket server when in structured_data mode,
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub struct StructuredResponse {
    data: Option<Response>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Response>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unique: Option<String>,
}

impl StructuredResponse {
    /// Convert a ResponseMessage into a Tokio message of StructureResponse
    pub fn data(data: Response, cache: Option<bool>) -> Message {
        Self::data_with_unique(data, cache, None)
    }

    /// Convert a ResponseMessage with an optional request id into a Tokio message of StructureResponse
    pub fn data_with_unique(
        data: Response,
        cache: Option<bool>,
        unique: Option<String>,
    ) -> Message {
        let x = Self {
            data: Some(data),
            error: None,
            cache,
            unique,
        };
        Message::Text(serde_json::to_string(&x).unwrap_or_default().into())
    }

    /// Convert a ErrorResponse into a Tokio message of StructureResponse
    pub fn _error(data: Response) -> Message {
        let x = Self {
            error: Some(data),
            data: None,
            cache: None,
            unique: None,
        };
        Message::Text(serde_json::to_string(&x).unwrap_or_default().into())
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn structured_response_keeps_unique() {
        let message = StructuredResponse::data_with_unique(
            Response::LedStatus { status: true },
            None,
            Some(String::from("01ARZ3NDEKTSV4RRFFQ69G5FAV")),
        );
        let Message::Text(text) = message else {
            unreachable!("Should be text");
        };
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["unique"], "01ARZ3NDEKTSV4RRFFQ69G5FAV");
        assert!(value.get("cache").is_none());
    }

    #[test]
    fn structured_response_encodes_error() {
        let message = StructuredResponse::data_with_unique(
            Response::Error(String::from("alarm already exists")),
            None,
            Some(String::from("01ARZ3NDEKTSV4RRFFQ69G5FAV")),
        );
        let Message::Text(text) = message else {
            unreachable!("Should be text");
        };
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["data"]["name"], "error");
        assert_eq!(value["data"]["data"], "alarm already exists");
        assert_eq!(value["unique"], "01ARZ3NDEKTSV4RRFFQ69G5FAV");
    }
}
