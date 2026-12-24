use crate::ble::{DeviceId, session::{Error, SessionId}};

pub enum SessionCmd {
    Disconnect,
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
        device_id: DeviceId,
        session_id: SessionId,
    },
}
