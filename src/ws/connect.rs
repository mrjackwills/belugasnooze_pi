use std::time::Duration;

use crate::{app_env::AppEnv, app_error::AppError, message_handler::WsStream};
use serde::{Deserialize, Serialize};
use tokio_tungstenite::{self, connect_async, tungstenite::http::StatusCode};

const TOKEN_REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const WS_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Serialize, Deserialize)]
struct PostRequest<'a> {
    key: &'a str,
    password: &'a str,
}

impl<'a> From<&'a AppEnv> for PostRequest<'a> {
    fn from(app_envs: &'a AppEnv) -> Self {
        Self {
            key: &app_envs.ws_apikey,
            password: &app_envs.ws_password,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
// This is an ULID, but probably no need to parse it as such
struct PostResponse {
    response: String,
}

/// Make a https request to get an access token
async fn get_auth_token(app_envs: &AppEnv) -> Result<String, AppError> {
    let response = reqwest::Client::builder()
        .connect_timeout(TOKEN_REQUEST_TIMEOUT)
        .timeout(TOKEN_REQUEST_TIMEOUT)
        .gzip(true)
        .brotli(true)
        .user_agent(format!(
            "{}/{}",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION")
        ))
        .build()?
        .post(&app_envs.ws_token_address)
        .json(&PostRequest::from(app_envs))
        .send()
        .await?;
    let status = response.status();
    let status_error = response.error_for_status_ref().err();
    let body = response.text().await.unwrap_or_default();
    let parsed = serde_json::from_str::<PostResponse>(&body).ok();
    if status_error.is_some() {
        let message = parsed.map_or_else(
            || format!("HTTP {status}"),
            |data| data.response,
        );
        return Err(AppError::TokenRequest(message));
    }
    let token = parsed
        .map(|data| data.response)
        .ok_or_else(|| AppError::TokenRequest(format!("invalid response: {body}")))?;
    if !is_ulid(&token) {
        return Err(AppError::InvalidToken(token));
    }
    Ok(token)
}

fn is_ulid(value: &str) -> bool {
    if value.len() != 26 {
        return false;
    }
    let uppercase = value.to_ascii_uppercase();
    let Some(first) = uppercase.bytes().next() else {
        return false;
    };
    if !matches!(first, b'0'..=b'7') {
        return false;
    }
    uppercase.bytes().all(|b| {
        matches!(
            b,
            b'0'..=b'9' | b'A'..=b'H' | b'J' | b'K' | b'M' | b'N' | b'P'..=b'T' | b'V'..=b'Z'
        )
    })
}

/// Connect to websocket server
pub async fn ws_upgrade(app_envs: &AppEnv) -> Result<WsStream, AppError> {
    let url = format!(
        "{}/{}",
        app_envs.ws_address,
        get_auth_token(app_envs).await?
    );
    let (socket, response) = tokio::time::timeout(WS_HANDSHAKE_TIMEOUT, connect_async(url))
        .await
        .map_err(|_| AppError::WsTimeout)?
        .map_err(|i| AppError::TungsteniteConnect(i.to_string()))?;
    match response.status() {
        StatusCode::SWITCHING_PROTOCOLS => Ok(socket),
        _ => Err(AppError::WsStatus),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_ulid_validation() {
        assert!(is_ulid("01ARZ3NDEKTSV4RRFFQ69G5FAV"));
        assert!(is_ulid("01arz3ndektsv4rrffq69g5fav"));
        assert!(!is_ulid("token"));
        assert!(!is_ulid("01ARZ3NDEKTSV4RRFFQ69G5FAI"));
        assert!(!is_ulid("81ARZ3NDEKTSV4RRFFQ69G5FAV"));
    }
}
