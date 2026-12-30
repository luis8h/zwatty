use tokio::sync::{
    mpsc::{self},
    oneshot::{self},
};

use crate::ble::{BleResult, DeviceSnapshot, Error, session::SessionCmd};

#[derive(Clone, Debug)]
pub struct DeviceHandle {
    cmd_tx: mpsc::Sender<SessionCmd>,
}

impl DeviceHandle {
    pub(super) fn new(cmd_tx: mpsc::Sender<SessionCmd>) -> Self {
        Self { cmd_tx }
    }

    pub async fn snapshot(&self) -> BleResult<DeviceSnapshot> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(SessionCmd::Snapshot(tx))
            .await
            .map_err(|_| Error::SessionUnavailable)?;
        rx.await.map_err(|_| Error::SessionUnavailable)
    }

    pub async fn disconnect(&self) -> BleResult<()> {
        self.cmd_tx
            .send(SessionCmd::Disconnect)
            .await
            .map_err(|_| Error::SessionUnavailable)?;
        Ok(())
    }
}
