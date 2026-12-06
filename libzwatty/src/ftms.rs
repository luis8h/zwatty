use btleplug::api::CentralEvent;
use btleplug::platform::Peripheral;
use btleplug::{
    api::{Central, Manager as _, Peripheral as _, ScanFilter},
    platform::{Adapter, Manager},
};

use thiserror::Error;
use tokio_stream::Stream;
// use tokio_stream::StreamExt;
use futures::stream::StreamExt;
// use uuid::Uuid;

// const FTMS_UUID: Uuid = Uuid::from_u128(0x00001826_0000_1000_8000_00805f9b34fb);
// const INDOOR_BIKE_DATA_UUID: Uuid = Uuid::from_u128(0x00002ad2_0000_1000_8000_00805f9b34fb);

#[derive(Debug, Error)]
pub enum FtmsError {
    #[error("Btle error: {0}")]
    Btle(#[from] btleplug::Error),

    #[error("No ble adapter found")]
    NoAdapter,
}

#[derive(Debug)]
pub struct BleDeviceInfo {
    pub id: String,
    pub name: Option<String>,
}

impl BleDeviceInfo {
    async fn from_peripheral(value: &Peripheral) -> Result<Self, btleplug::Error> {
        let props = value.properties().await?;

        Ok(Self {
            id: value.id().to_string(),
            name: props.and_then(|p| p.local_name),
        })
    }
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

    pub fn scan(
        &self,
    ) -> impl Future<
        Output = Result<std::pin::Pin<Box<dyn Stream<Item = BleDeviceInfo> + Send>>, FtmsError>,
    > {
        async move {
            self.start_scan().await?;

            let events = self.adapter.events().await?;

            let taken = events.filter_map(|e| async move {
                match e {
                    CentralEvent::DeviceDiscovered(_) => Some(BleDeviceInfo {
                        id: "TestID".into(),
                        name: Some("TestName".into()),
                    }),
                    _ => None,
                }
            });

            // Ok(Box::pin(taken))
            let stream: std::pin::Pin<Box<dyn Stream<Item = BleDeviceInfo> + Send + '_>> =
                Box::pin(taken);
            Ok(stream)
        }
    }

    pub async fn get_devices(&self) -> Result<Vec<BleDeviceInfo>, FtmsError> {
        let peripherals = self.adapter.peripherals().await?;
        let mut devices: Vec<BleDeviceInfo> = Vec::with_capacity(peripherals.len());

        for peripheral in &peripherals {
            let info = BleDeviceInfo::from_peripheral(peripheral).await?;
            devices.push(info);
        }

        Ok(devices)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[tokio::test]
    async fn test_anything() {
        let ble = BleWrapper::try_new()
            .await
            .expect("error creating ble wrapper");
        let mut st = ble.scan().await.expect("error creating stream");

        while let Some(e) = st.next().await {
            println!("{:?}", e);
        }
    }
}
