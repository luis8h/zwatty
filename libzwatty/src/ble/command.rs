use tokio::sync::oneshot;

use crate::ble::{BleResult, ConnectedSession, DeviceId, DiscoveredDevice};

pub(super) enum BleCommand {
    StartScan(oneshot::Sender<BleResult<()>>),
    StopScan(oneshot::Sender<BleResult<()>>),
    Connect {
        id: DeviceId,
        respond_to: oneshot::Sender<BleResult<ConnectedSession>>,
    },
    ResolveByString {
        id: String,
        respond_to: oneshot::Sender<BleResult<DiscoveredDevice>>,
    },
    // TODO: add this later to create a simple to use api (avoid manual round trip)
    // BleCommand::ConnectByString(String)
}
