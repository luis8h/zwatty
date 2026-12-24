use crate::ble::BleError;
use crate::ble::DiscoveredDevice;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::oneshot;

use super::BleCommand;

#[derive(Clone)]
pub struct BleHandle {
    commands: UnboundedSender<BleCommand>,
}

impl BleHandle {
    pub fn new(command_tx: UnboundedSender<BleCommand>) -> Self {
        Self {
            commands: command_tx,
        }
    }

    pub fn send(&self, command: BleCommand) -> Result<(), SendError<BleCommand>> {
        self.commands.send(command)
    }

    pub async fn find_by_id_string(&self, id: impl Into<String>) -> Result<DiscoveredDevice, BleError> {
        let (tx, rx) = oneshot::channel();
        let cmd = BleCommand::ResolveByString {
            id: id.into(),
            respond_to: tx,
        };
        self.commands.send(cmd)?;
        rx.await?
    }
}
