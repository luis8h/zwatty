use libzwatty::ble::{BleCommand, BleEvent, BleService};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{App, BleDeviceWrapper};
use crate::event::{AppEvent, Event};
use crate::toasts::Toast;

pub async fn update(app: &mut App, event: Event, ble: &BleService) {
    match event {
        Event::Tick | Event::Mouse(_) | Event::Resize(..) => {}
        Event::Key(key) => on_key(app, key, ble).await,
        Event::App(AppEvent::Ble(event)) => on_ble_event(event, app),
    }
}

fn on_ble_event(event: BleEvent, app: &mut App) {
    match event {
        BleEvent::DevicesUpdated(ble_devices) => {
            let selected_id = app.get_selected_id();

            let mut devices: Vec<BleDeviceWrapper> =
                ble_devices.into_iter().map(|d| d.into()).collect();
            devices.sort_unstable_by(|a, b| a.name.cmp(&b.name));

            let next_index = selected_id.and_then(|id| app.devices.iter().position(|d| d.id == id));
            app.devices = devices;

            app.device_list_state.select(next_index);
        }
        BleEvent::ScanStarted => app.scan_enabled = true,
        BleEvent::ScanStopped => app.scan_enabled = false,
        BleEvent::Error(service_error) => {
            tracing::error!("Ble Service Error: {:?}", service_error);
            app.add_ble_service_error(service_error);
        },
        BleEvent::Connected(device) => {
            app.toasts.push(Toast::new_info(format!(
                "Connected to device: {}",
                device.name.unwrap_or("<unknown>".into())
            )));
        }
    }
}

async fn on_key(app: &mut App, key: KeyEvent, ble: &BleService) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => app.exit(),
        KeyCode::Down => app.device_list_state.select_next(),
        KeyCode::Up => app.device_list_state.select_previous(),
        KeyCode::Char('f') => app.filter_enabled = !app.filter_enabled,
        KeyCode::Char('s') => {
            if app.scan_enabled {
                tracing::debug!("Sending stop scan command");
                if ble.commands.send(BleCommand::StopScan).is_err() {
                    tracing::error!("Error sending Stop Scan command");
                    app.toasts
                        .push(Toast::new_err("Error sending Stop Scan command"))
                };
            } else {
                tracing::debug!("Sending start scan command");
                if ble.commands.send(BleCommand::StartScan).is_err() {
                    tracing::error!("Error sending Start Scan command");
                    app.toasts
                        .push(Toast::new_err("Error sending Start Scan command"))
                };
            }
        }
        KeyCode::Enter => {
            let Some(selected_id) = app.get_selected_id() else {
                return;
            };

            // TODO: to improve this later and remove the extra round trip, the tui (or the library)
            // could keep an id registry which allows it to map the String ids back to
            // DeviceId(PeripheralId) -> they cannot be constructed directly
            let Ok(device) = ble.find_by_id_string(selected_id).await else {
                // TODO: show error message to user
                tracing::error!("Unable to find the device");
                app.toasts.push(Toast::new_err("Unable to find the device"));
                return;
            };

            if ble.commands.send(BleCommand::Connect(device.id)).is_err() {
                // TODO: show error message to user
                tracing::error!("Unable to send Connect Command");
                app.toasts
                    .push(Toast::new_err("Unable to send Connect Command"));
            }
        }
        KeyCode::Char('c' | 'C') if key.modifiers == KeyModifiers::CONTROL => app.exit(),
        _ => {}
    }
}
