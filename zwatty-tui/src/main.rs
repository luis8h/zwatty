use std::io;

use ratatui::{Terminal, backend::CrosstermBackend};

mod ble_scanner;

pub mod app;
pub mod event;
pub mod tui;
pub mod ui;
pub mod update;

use app::App;
use event::{Event, EventHandler};

use crate::tui::Tui;

// #[tokio::main]
fn main() -> io::Result<()> {
    let mut app = App::new();

    let backend = CrosstermBackend::new(std::io::stderr());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(250);
    let mut tui = Tui::new(terminal, events);
    tui.enter().expect("failed to enter tui");

    while !app.exit {
        tui.draw(&mut app).expect("failed to draw tui");

        match tui.events.next().expect("failed to retrieve next event") {
            Event::Tick => {}
            Event::Key(key_event) => update::update(&mut app, key_event),
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
        };
    }

    tui.exit();

    Ok(())
}
