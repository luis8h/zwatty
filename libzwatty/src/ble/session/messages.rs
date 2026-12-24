use crate::ble::{ConnectedDevice, DeviceId, session::{Error, SessionId}};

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
        session_id: SessionId,
        device: ConnectedDevice,
    },
}
