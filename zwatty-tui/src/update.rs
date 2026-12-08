use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::App;
use crate::event::{AppEvent, Event};

pub fn update(app: &mut App, event: Event) {
    match event {
        Event::Tick | Event::Mouse(_) | Event::Resize(..) => {}
        Event::Key(key) => on_key(app, key),
        Event::App(AppEvent::DevicesUpdated(devices)) => {
            let selected_id = app
                .device_list_state
                .selected()
                .and_then(|i| app.devices.get(i))
                .map(|d| d.id.clone());

            app.devices = devices;

            let next_index = selected_id.and_then(|id| app.devices.iter().position(|d| d.id == id));

            app.device_list_state.select(next_index);
        }
        Event::App(AppEvent::BleError(err)) => app.status = Some(err),
    }
}

fn on_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => app.exit(),
        KeyCode::Down => app.device_list_state.select_next(),
        KeyCode::Up => app.device_list_state.select_previous(),
        KeyCode::Char('f') => app.filter_supported = !app.filter_supported,
        KeyCode::Char('s') => {
            if app.scan_enabled {
                // stop scanning and disable
            } else {
                // start scanning and enable
            }
        },
        KeyCode::Char('c' | 'C') if key.modifiers == KeyModifiers::CONTROL => app.exit(),
        _ => {}
    }
}
