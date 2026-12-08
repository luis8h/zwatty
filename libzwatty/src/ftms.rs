use btleplug::{
    api::{Central, Manager as _, Peripheral, ScanFilter}, platform::{Adapter, Manager},
};

use thiserror::Error;

use crate::ftms::ble_device::{BleDevice, DeviceId};

pub mod ble_device;
mod cfg;


#[derive(Debug, Error)]
pub enum FtmsError {
    #[error("Btle error: {0}")]
    Btle(#[from] btleplug::Error),

    #[error("No ble adapter found")]
    NoAdapter,
}

pub struct BleWrapper {
    adapter: Adapter,
}

impl BleWrapper {
    pub async fn try_new() -> Result<Self, FtmsError> {
        let manager = Manager::new().await?;

        // Get the first Bluetooth adapter
        let adapters = manager.adapters().await?;
        let central = adapters.into_iter().next().ok_or(FtmsError::NoAdapter)?;

        Ok(Self { adapter: central })
    }

    pub async fn start_scan(&self) -> Result<(), FtmsError> {
        self.adapter.start_scan(ScanFilter::default()).await?;
        Ok(())
    }

    pub async fn stop_scan(&self) -> Result<(), FtmsError> {
        self.adapter.stop_scan().await?;
        Ok(())
    }

    // NOTE: next up: implement a connect method that enables streaming of all the data that
    // the device provides into a log in the tui maybe
    pub async fn connect(&self, id: &DeviceId) -> Result<(), FtmsError> {
        let peri = self.adapter.peripheral(id.as_ref()).await?;
        peri.connect().await?;
        Ok(())
    }

    pub async fn get_devices(&self) -> Result<Vec<BleDevice>, FtmsError> {
        let peripherals = self.adapter.peripherals().await?;
        let mut devices: Vec<BleDevice> = Vec::with_capacity(peripherals.len());

        for peripheral in &peripherals {
            let info = BleDevice::load_from_peripheral(peripheral).await?;
            devices.push(info);
        }

        Ok(devices)
    }
}

#[cfg(test)]
mod test {
    use super::*;

}
