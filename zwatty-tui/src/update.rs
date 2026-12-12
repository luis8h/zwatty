use libzwatty::ble::{BleCommand, BleEvent};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokio::sync::mpsc::UnboundedSender;

use crate::app::{App, BleDeviceWrapper};
use crate::event::{AppEvent, Event};

pub fn update(app: &mut App, event: Event, ble_commands: &UnboundedSender<BleCommand>) {
    match event {
        Event::Tick | Event::Mouse(_) | Event::Resize(..) => {}
        Event::Key(key) => on_key(app, key, ble_commands),
        Event::App(AppEvent::Ble(event)) => on_ble_event(event, app),
    }
}

fn on_ble_event(event: BleEvent, app: &mut App) {
    match event {
        BleEvent::DevicesUpdated(ble_devices) => {
            let selected_id = app
                .device_list_state
                .selected()
                .and_then(|i| app.devices.get(i))
                .map(|d| d.id.clone());

            let mut devices: Vec<BleDeviceWrapper> =
                ble_devices.into_iter().map(|d| d.into()).collect();
            devices.sort_unstable_by(|a, b| a.name.cmp(&b.name));

            app.devices = devices;

            let next_index = selected_id.and_then(|id| app.devices.iter().position(|d| d.id == id));

            app.device_list_state.select(next_index);
        }
        BleEvent::ScanStarted => app.scan_enabled = true,
        BleEvent::ScanStopped => app.scan_enabled = false,
        BleEvent::Error(_service_error) => todo!(),
        BleEvent::Connected(device) => {

        },
    }
}

fn on_key(app: &mut App, key: KeyEvent, ble_commands: &UnboundedSender<BleCommand>) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => app.exit(),
        KeyCode::Down => app.device_list_state.select_next(),
        KeyCode::Up => app.device_list_state.select_previous(),
        KeyCode::Char('f') => app.filter_enabled = !app.filter_enabled,
        KeyCode::Char('s') => {
            if app.scan_enabled {
                if ble_commands.send(BleCommand::StopScan).is_err() {
                    todo!()
                };
            } else {
                if ble_commands.send(BleCommand::StartScan).is_err() {
                    todo!()
                };
            }
        }
        KeyCode::Char('c' | 'C') if key.modifiers == KeyModifiers::CONTROL => app.exit(),
        _ => {}
    }
}
