use crate::ble::{BleError, DiscoveredDevice};


// TODO: add Connecting(id) event to let the frontend know (maybe to show a loading spinner)
#[derive(Debug)]
pub enum BleEvent {
    DevicesUpdated(Vec<DiscoveredDevice>),
    ScanStarted,
    ScanStopped,
    Error(BleError),
    Connected(DiscoveredDevice),
}

