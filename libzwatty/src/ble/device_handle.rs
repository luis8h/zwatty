use tokio::sync::{
    mpsc::{self},
    oneshot::{self},
};

use crate::ble::{DeviceSnapshot, session::SessionCmd};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Session not available any more")]
    SessionUnavailable,
}
pub type DeviceResult<T> = Result<T, Error>;

#[derive(Clone, Debug)]
pub struct DeviceHandle {
    cmd_tx: mpsc::Sender<SessionCmd>,
}

impl DeviceHandle {
    pub(super) fn new(cmd_tx: mpsc::Sender<SessionCmd>) -> Self {
        Self { cmd_tx }
    }

    pub async fn snapshot(&self) -> DeviceResult<DeviceSnapshot> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(SessionCmd::Snapshot(tx))
            .await
            .map_err(|_| Error::SessionUnavailable)?;
        rx.await.map_err(|_| Error::SessionUnavailable)
    }

    pub async fn disconnect(&self) -> DeviceResult<()> {
        self.cmd_tx
            .send(SessionCmd::Disconnect)
            .await
            .map_err(|_| Error::SessionUnavailable)?;
        Ok(())
    }
}
