use crate::ble::BleError;
use crate::ble::ConnectedSession;
use crate::ble::DeviceId;
use crate::ble::DiscoveredDevice;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::oneshot;

use super::BleCommand;

#[derive(Clone)]
pub struct BleHandle {
    cmd_tx: UnboundedSender<BleCommand>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    #[error("Ble Runtime is not available any more")]
    RuntimeUnavailable,

    // TODO: maybe use from here and create/use the runtime error
    #[error("Ble Runtime returned Error")]
    RuntimeError,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Ble Runtime is not available any more")]
    RuntimeUnavailable,

    #[error("Connection failed")]
    ConnectionFailed,
}

impl BleHandle {
    pub fn new(command_tx: UnboundedSender<BleCommand>) -> Self {
        Self { cmd_tx: command_tx }
    }

    pub fn send(&self, command: BleCommand) -> Result<(), SendError<BleCommand>> {
        self.cmd_tx.send(command)
    }

    pub async fn find_by_id_string(
        &self,
        id: impl Into<String>,
    ) -> Result<DiscoveredDevice, BleError> {
        let (tx, rx) = oneshot::channel();
        let cmd = BleCommand::ResolveByString {
            id: id.into(),
            respond_to: tx,
        };
        self.cmd_tx.send(cmd)?;
        rx.await?
    }

    pub fn start_scan(&self) -> Result<(), Error> {
        self.cmd_tx
            .send(BleCommand::StartScan)
            .map_err(|_| Error::RuntimeUnavailable)
    }

    // TODO: revise error handling here (maybe use a dedicated ConnectError enum with different variants)
    pub async fn connect(&self, id: DeviceId) -> Result<ConnectedSession, ConnectError> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(BleCommand::Connect { id, respond_to: tx })
            .map_err(|_| ConnectError::RuntimeUnavailable)?;
        rx.await
            .map_err(|_| ConnectError::RuntimeUnavailable)?
            .map_err(|_| ConnectError::RuntimeError)
    }

    pub fn stop_scan(&self) -> Result<(), Error> {
        self.cmd_tx
            .send(BleCommand::StopScan)
            .map_err(|_| Error::RuntimeUnavailable)
    }
}
