use std::time::Duration;

use libzwatty::ftms::{BleDeviceInfo, BleWrapper};
use tokio::sync::mpsc::UnboundedSender;

pub enum AppEvent {
    DevicesUpdated(Vec<BleDeviceInfo>),
    BleError(String),
}

pub fn spawn_ble_scanner(tx: UnboundedSender<AppEvent>) {
    tokio::spawn(async move {
        let ble = match BleWrapper::try_new().await {
            Ok(ble) => ble,
            Err(err) => {
                _ = tx.send(AppEvent::BleError(err.to_string()));
                return;
            }
        };

        if let Err(err) = ble.start_scan().await {
            _ = tx.send(AppEvent::BleError(err.to_string()));
            return;
        }

        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;

            let event = match ble.get_devices().await {
                Ok(devices) => AppEvent::DevicesUpdated(devices),
                Err(err) => AppEvent::BleError(err.to_string()),
            };

            if tx.send(event).is_err() {
                return;
            }
        }
    });
}
