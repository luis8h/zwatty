use libzwatty::ble;
use libzwatty::ble::RuntimeHandle;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task;

use crate::app::{App, BleDeviceWrapper};
use crate::event::{AppEvent, Event};
use crate::toasts::Toast;

pub fn update(app: &mut App, event: Event, ble: &RuntimeHandle, event_tx: &UnboundedSender<Event>) {
    match event {
        Event::Tick | Event::Mouse(_) | Event::Resize(..) => {}
        Event::Key(key) => on_key(app, key, ble, event_tx),
        Event::App(AppEvent::Ble(event)) => on_ble_event(event, app),
        Event::App(AppEvent::Toast(toast)) => app.toasts.push(toast),
    }
}

fn on_ble_event(event: ble::Event, app: &mut App) {
    match event {
        ble::Event::DevicesUpdated(ble_devices) => {
            let selected_id = app.selected_device_id().cloned();

            let mut devices: Vec<BleDeviceWrapper> =
                ble_devices.into_iter().map(|d| d.into()).collect();
            devices.sort_unstable_by(|a, b| a.name.cmp(&b.name));

            app.devices = devices;
            app.restore_selection(selected_id.as_ref());
        }
        ble::Event::ScanStarted => app.scan_enabled = true,
        ble::Event::ScanStopped => app.scan_enabled = false,
        ble::Event::Error(service_error) => {
            tracing::error!("Ble Service Error: {:?}", service_error);
            app.add_ble_service_error(service_error);
        }
        ble::Event::SessionClosed(_, reason) => {
            // TODO: should i rather send to event_tx here? to have a unified channel
            app.toasts
                .push(Toast::new_info(format!("Session Closed: {:?}", reason)));
        }
    }
}

fn send_toast(event_tx: &UnboundedSender<Event>, toast: Toast) {
    if let Err(err) = event_tx.send(Event::App(AppEvent::Toast(toast))) {
        tracing::error!("Tried to send event, but there was an error: {err}")
    };
}

fn on_key(app: &mut App, key: KeyEvent, ble: &RuntimeHandle, event_tx: &UnboundedSender<Event>) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => app.exit(),
        KeyCode::Down => app.device_list_state.select_next(),
        KeyCode::Up => app.device_list_state.select_previous(),
        KeyCode::Char('f') => {
            let selected_id = app.selected_device_id().cloned();
            app.filter_enabled = !app.filter_enabled;
            app.restore_selection(selected_id.as_ref());
        }
        KeyCode::Char('s') => {
            let event_tx = event_tx.clone();
            let ble = ble.clone();
            if !app.scan_enabled {
                task::spawn(async move {
                    if let Err(e) = ble.start_scan().await {
                        send_toast(
                            &event_tx,
                            Toast::new_err(format!("Error starting scan: {e}")),
                        );
                    }
                });
            } else {
                task::spawn(async move {
                    if let Err(e) = ble.stop_scan().await {
                        send_toast(
                            &event_tx,
                            Toast::new_err(format!("Error stopping scan: {e}")),
                        );
                    }
                });
            }
        }
        KeyCode::Enter => {
            let Some(selected_id) = app.selected_device_id().cloned() else {
                return;
            };
            let ble = ble.clone();
            let event_tx = event_tx.clone();

            tokio::spawn(async move {
                match ble.connect(selected_id).await {
                    Err(err) => {
                        send_toast(
                            &event_tx,
                            Toast::new_err(format!("Error connecting to device: {err}")),
                        );
                    }
                    Ok(session) => {
                        send_toast(
                            &event_tx,
                            Toast::new_info(format!(
                                "Connected to device: {}",
                                session.snapshot.name.unwrap_or("<unknown>".into())
                            )),
                        );
                    }
                }
            });
        }
        KeyCode::Char('c' | 'C') if key.modifiers == KeyModifiers::CONTROL => app.exit(),
        _ => {}
    }
}
