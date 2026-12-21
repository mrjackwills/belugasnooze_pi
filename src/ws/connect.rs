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
    Ok(reqwest::Client::builder()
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
        .await?
        .json::<PostResponse>()
        .await?
        .response)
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
