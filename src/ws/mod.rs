mod connect;
mod connection_details;
mod socket;
mod ws_sender;

use connect::ws_upgrade;
use tokio::sync::mpsc;

use crate::{Tx, app_env::AppEnv, message_handler::Msg};

pub use connection_details::ConnectionDetails;
pub use socket::Socket;
pub use ws_sender::WSSender;

/// Try to open a WS connection once, and report the result to the message handler.
async fn open_connection(
    app_envs: &AppEnv,
    tx: &Tx<Msg>,
    connection_details: &mut ConnectionDetails,
) {
    tracing::info!("in connection loop, awaiting delay then try to connect");
    connection_details.reconnect_delay().await;

    match ws_upgrade(app_envs).await {
        Ok(socket) => {
            tracing::info!("connected in ws_upgrade match");
            connection_details.valid_connect();
            tx.send(Msg::WsConnected(Box::new(socket))).await.ok();
        }
        Err(e) => {
            tracing::error!("connection::{e}");
            connection_details.fail_connect();
            tx.send(Msg::WsClose).await.ok();
        }
    }
}

/// Handle for the message handler to ask for the next connection attempt.
#[derive(Debug)]
pub struct ConnectionTask(mpsc::Sender<()>);

impl ConnectionTask {
    /// Ask for one connection attempt. Drop the request when one is already queued.
    pub fn reconnect(&self) {
        if let Err(e) = self.0.try_send(()) {
            tracing::debug!("reconnect request dropped: {e}");
        }
    }
}

/// Start the connection task. The task owns the connection details and reconnect state.
pub fn start_connection_task(app_envs: AppEnv, tx: Tx<Msg>) -> ConnectionTask {
    let (request_tx, mut request_rx) = mpsc::channel::<()>(1);
    tokio::spawn(async move {
        let mut connection_details = ConnectionDetails::new();
        loop {
            open_connection(&app_envs, &tx, &mut connection_details).await;
            if request_rx.recv().await.is_none() {
                break;
            }
        }
    });
    ConnectionTask(request_tx)
}
