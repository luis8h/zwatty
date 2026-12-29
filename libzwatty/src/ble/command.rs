use tokio::sync::oneshot;

use crate::ble::{BleError, DeviceHandle, DeviceId, DeviceSnapshot, DiscoveredDevice, session};

pub struct ConnectedSession {
    pub snapshot: DeviceSnapshot,
    pub handle: DeviceHandle,
}

pub enum BleCommand {
    StartScan,
    StopScan,
    Connect {
        id: DeviceId,
        respond_to: oneshot::Sender<Result<ConnectedSession, session::Error>>,
    },
    ResolveByString {
        id: String,
        respond_to: oneshot::Sender<Result<DiscoveredDevice, BleError>>,
    },
    // TODO: add this later to create a simple to use api (avoid manual round trip)
    // BleCommand::ConnectByString(String)
}
