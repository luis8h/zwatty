use tokio::sync::oneshot;

use crate::ble::{DeviceSnapshot, DeviceId, session::{Error, SessionId}};

pub enum SessionCmd {
    Disconnect,
    Snapshot(oneshot::Sender<DeviceSnapshot>),
}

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
