#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("btleplug Error: {0}")]
    Backend(#[from] btleplug::Error),

    #[error("No ble Adapter found")]
    NoAdapter,

    #[error("Device not found")]
    DeviceNotFound,

    #[error("Session already exists for this device")]
    SessionAlreadyExists,

    #[error("BLE runtime is no longer accepting commands")]
    RuntimeUnavailable,

    #[error("Session does is no longer accepting commands")]
    SessionUnavailable,

    #[error("BLE request was sent but its reply channel closed without a response")]
    ResponseDropped,
}

pub type BleResult<T> = Result<T, Error>;
