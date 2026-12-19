use tokio::sync::oneshot;

use crate::ble::{BleDevice, BleError, DeviceId};

pub enum BleCommand {
    StartScan,
    StopScan,
    Connect(DeviceId),
    ResolveByString {
        id: String,
        respond_to: oneshot::Sender<Result<BleDevice, BleError>>,
    },
    // TODO: add this later to create a simple to use api (avoid manual round trip)
    // BleCommand::ConnectByString(String)
}
