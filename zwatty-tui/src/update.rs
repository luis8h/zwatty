use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::App;
use crate::event::{AppEvent, Event};

pub fn update(app: &mut App, event: Event) {
    match event {
        Event::Tick | Event::Mouse(_) | Event::Resize(..) => {}
        Event::Key(key) => on_key(app, key),
        Event::App(AppEvent::DevicesUpdated(devices)) => app.devices = devices,
        Event::App(AppEvent::BleError(err)) => app.status = Some(err),
    }
}

fn on_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => app.exit(),
        KeyCode::Char('c' | 'C') if key.modifiers == KeyModifiers::CONTROL => app.exit(),
        _ => {}
    }
}
