use crate::ble::{BleError, DeviceHandle, DeviceSnapshot, DiscoveredDevice};


// TODO: add Connecting(id) event to let the frontend know (maybe to show a loading spinner)
#[derive(Debug)]
pub enum Event {
    DevicesUpdated(Vec<DiscoveredDevice>),
    ScanStarted,
    ScanStopped,
    Error(BleError),
    DeviceConnected{device: DeviceSnapshot, handle: DeviceHandle},
}

