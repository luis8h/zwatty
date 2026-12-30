use crate::ble::BleResult;
use crate::ble::ConnectedSession;
use crate::ble::DeviceId;
use crate::ble::DiscoveredDevice;
use crate::ble::Error;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::oneshot;

use super::BleCommand;

#[derive(Clone)]
pub struct BleHandle {
    cmd_tx: UnboundedSender<BleCommand>,
}

impl BleHandle {
    pub fn new(command_tx: UnboundedSender<BleCommand>) -> Self {
        Self { cmd_tx: command_tx }
    }

    pub fn send(&self, command: BleCommand) -> Result<(), SendError<BleCommand>> {
        self.cmd_tx.send(command)
    }

    pub async fn find_by_id_string(&self, id: impl Into<String>) -> BleResult<DiscoveredDevice> {
        let (tx, rx) = oneshot::channel();
        let cmd = BleCommand::ResolveByString {
            id: id.into(),
            respond_to: tx,
        };
        self.cmd_tx
            .send(cmd)
            .map_err(|_| Error::RuntimeUnavailable)?;
        rx.await.map_err(|_| Error::ResponseDropped)?
    }

    pub fn start_scan(&self) -> Result<(), Error> {
        self.cmd_tx
            .send(BleCommand::StartScan)
            .map_err(|_| Error::RuntimeUnavailable)

        // TODO: maybe avait result here
    }

    pub async fn connect(&self, id: DeviceId) -> BleResult<ConnectedSession> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx
            .send(BleCommand::Connect { id, respond_to: tx })
            .map_err(|_| Error::RuntimeUnavailable)?;
        rx.await.map_err(|_| Error::ResponseDropped)?
    }

    pub fn stop_scan(&self) -> Result<(), Error> {
        self.cmd_tx
            .send(BleCommand::StopScan)
            .map_err(|_| Error::RuntimeUnavailable)

        // TODO: maybe await result here
    }
}
