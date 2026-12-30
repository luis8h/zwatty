use libzwatty::ble::{BleCommand, Error, RuntimeHandle};
use libzwatty::ble;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokio::sync::mpsc::UnboundedSender;

use crate::app::{App, BleDeviceWrapper};
use crate::event::{AppEvent, Event};
use crate::toasts::Toast;

pub fn update(app: &mut App, event: Event, ble: &RuntimeHandle, event_tx: &UnboundedSender<Event>) {
    match event {
        Event::Tick | Event::Mouse(_) | Event::Resize(..) => {}
        Event::Key(key) => on_key(app, key, ble, event_tx),
        Event::App(AppEvent::Ble(event)) => on_ble_event(event, app),
    }
}

fn on_ble_event(event: ble::Event, app: &mut App) {
    match event {
        ble::Event::DevicesUpdated(ble_devices) => {
            let selected_id = app.get_selected_id();

            let mut devices: Vec<BleDeviceWrapper> =
                ble_devices.into_iter().map(|d| d.into()).collect();
            devices.sort_unstable_by(|a, b| a.name.cmp(&b.name));

            let next_index = selected_id.and_then(|id| app.devices.iter().position(|d| d.id == id));
            app.devices = devices;

            app.device_list_state.select(next_index);
        }
        ble::Event::ScanStarted => app.scan_enabled = true,
        ble::Event::ScanStopped => app.scan_enabled = false,
        ble::Event::Error(service_error) => {
            tracing::error!("Ble Service Error: {:?}", service_error);
            app.add_ble_service_error(service_error);
        }
        ble::Event::DeviceConnected(device_id) => {
            app.toasts.push(Toast::new_info(format!(
                "Connected to device: {}",
                device.name.unwrap_or("<unknown>".into())
            )));
        }
    }
}

fn on_key(app: &mut App, key: KeyEvent, ble: &RuntimeHandle, event_tx: &UnboundedSender<Event>) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => app.exit(),
        KeyCode::Down => app.device_list_state.select_next(),
        KeyCode::Up => app.device_list_state.select_previous(),
        KeyCode::Char('f') => app.filter_enabled = !app.filter_enabled,
        KeyCode::Char('s') => {
            if app.scan_enabled {
                tracing::debug!("Sending stop scan command");
                if ble.send(BleCommand::StopScan).is_err() {
                    tracing::error!("Error sending Stop Scan command");
                    app.toasts
                        .push(Toast::new_err("Error sending Stop Scan command"))
                };
            } else {
                tracing::debug!("Sending start scan command");
                if ble.send(BleCommand::StartScan).is_err() {
                    tracing::error!("Error sending Start Scan command");
                    app.toasts
                        .push(Toast::new_err("Error sending Start Scan command"))
                };
            }
        }
        KeyCode::Enter => {
            let Some(selected_id) = app.get_selected_id().map(str::to_owned) else {
                return;
            };
            let ble = ble.clone();
            let event_tx = event_tx.clone();

            tokio::spawn(async move {
                let result: Result<(), Error> = async {
                    // TODO: to improve this later and remove the extra round trip, the tui (or the library)
                    let device = ble.find_by_id_string(selected_id).await?;
                    ble.send(BleCommand::Connect(device.id))?;
                    Ok(())
                }
                .await;

                if let Err(err) = result {
                    // TODO: add proper logging here
                    let _ = event_tx.send(Event::App(AppEvent::Ble(ble::Event::Error(err))));
                }
            });
        }
        KeyCode::Char('c' | 'C') if key.modifiers == KeyModifiers::CONTROL => app.exit(),
        _ => {}
    }
}
