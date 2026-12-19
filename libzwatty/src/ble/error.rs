use thiserror::Error;

use crate::ble::BleCommand;



// TODO: maybe rename to Error so that it can be used with ble::Error (use thiserror::Error for the
// derive)
#[derive(Debug, Error)]
pub enum BleError {
    #[error("Ble Error: {0}")]
    BleError(#[from] btleplug::Error),

    #[error("No ble Adapter")]
    NoAdapter,

    #[error("Device not found")]
    DeviceNotFound,

    #[error("BLE service task is no longer running")]
    ServiceClosed(#[from] tokio::sync::mpsc::error::SendError<BleCommand>),

    #[error("BLE service dropped response channel before replying")]
    ResponseDropped(#[from] tokio::sync::oneshot::error::RecvError),

    #[error("BLE Connection timed out")]
    ConnectTimeout,
}
