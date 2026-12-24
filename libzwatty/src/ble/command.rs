use tokio::sync::oneshot;

use crate::ble::{BleError, DeviceId, DiscoveredDevice};

pub enum BleCommand {
    StartScan,
    StopScan,
    Connect(DeviceId),
    ResolveByString {
        id: String,
        respond_to: oneshot::Sender<Result<DiscoveredDevice, BleError>>,
    },
    // TODO: add this later to create a simple to use api (avoid manual round trip)
    // BleCommand::ConnectByString(String)
}
