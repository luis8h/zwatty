use tokio::sync::oneshot;

use crate::ble::{DeviceId, DeviceSnapshot, Error, session::SessionId};

pub enum SessionCmd {
    Disconnect,
    Snapshot(oneshot::Sender<DeviceSnapshot>),
}

#[derive(Debug)]
pub enum CloseReason {
    DeviceNotFound,
    ReceivedCloseCmd,
    TokenCancelled,
    Error(Error),
}

pub enum SessionEvent {
    SessionClosed {
        device_id: DeviceId,
        reason: CloseReason,
    },
    SessionReady {
        session_id: SessionId,
        device: DeviceSnapshot,
    },
}
