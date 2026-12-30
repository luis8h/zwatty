use crate::ble::{DeviceId, DiscoveredDevice, Error, session::CloseReason};


// TODO: add Connecting(id) event to let the frontend know (maybe to show a loading spinner)
#[derive(Debug)]
pub enum Event {
    DevicesUpdated(Vec<DiscoveredDevice>),
    ScanStarted,
    ScanStopped,
    Error(Error),
    SessionClosed(DeviceId, CloseReason),
}
