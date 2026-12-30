use tokio::sync::oneshot;

use crate::ble::{DeviceHandle, DeviceId, DeviceSnapshot, DiscoveredDevice, Error};

pub struct ConnectedSession {
    pub snapshot: DeviceSnapshot,
    pub handle: DeviceHandle,
}

pub enum BleCommand {
    StartScan,
    StopScan,
    Connect {
        id: DeviceId,
        respond_to: oneshot::Sender<Result<ConnectedSession, Error>>,
    },
    ResolveByString {
        id: String,
        respond_to: oneshot::Sender<Result<DiscoveredDevice, Error>>,
    },
    // TODO: add this later to create a simple to use api (avoid manual round trip)
    // BleCommand::ConnectByString(String)
}
