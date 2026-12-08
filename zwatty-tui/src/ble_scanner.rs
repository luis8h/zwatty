use std::time::Duration;

use libzwatty::ftms::BleWrapper;
use tokio::sync::mpsc::UnboundedSender;

use crate::event::{AppEvent, Event};

// maybe use a channel to input messages like start and stop scanning here too?
// or use this only for scanning and stop it by dropping the channel??
pub fn spawn_ble_scanner(tx: UnboundedSender<Event>) {
    tokio::spawn(async move {
        let send = |e: AppEvent| tx.send(Event::App(e));

        let ble = match BleWrapper::try_new().await {
            Ok(ble) => ble,
            Err(err) => {
                _ = send(AppEvent::BleError(err.to_string()));
                return;
            }
        };

        if let Err(err) = ble.start_scan().await {
            _ = send(AppEvent::BleError(err.to_string()));
            return;
        }

        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            tokio::select! {
                _ = tx.closed() => return, // UI is gone, stop scanning
                _ = interval.tick() => {}
            }

            let event = match ble.get_devices().await {
                Ok(mut devices) => {
                    devices.sort_unstable_by(|a, b| a.name.cmp(&b.name));
                    AppEvent::DevicesUpdated(devices)
                }
                Err(err) => AppEvent::BleError(err.to_string()),
            };

            if send(event).is_err() {
                return;
            }
        }
    });
}
