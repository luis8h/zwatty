
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Peripheral not found: {0}")]
    Ble(#[from] btleplug::Error),

    #[error("Connection failed")]
    ConnectionFailed,
}
