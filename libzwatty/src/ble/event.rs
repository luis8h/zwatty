use crate::ble::{BleDevice, BleError};


// TODO: add Connecting(id) event to let the frontend know (maybe to show a loading spinner)
#[derive(Debug)]
pub enum BleEvent {
    DevicesUpdated(Vec<BleDevice>),
    ScanStarted,
    ScanStopped,
    Error(BleError),
    Connected(BleDevice),
}

