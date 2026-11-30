use std::{io, time::Duration};

use color_eyre::Result;
use ratatui::{Terminal, backend::CrosstermBackend};

mod ble_scanner;
pub mod app;
pub mod event;
pub mod tui;
pub mod ui;
pub mod update;

use app::App;
use event::EventHandler;
use tui::Tui;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let mut app = App::new();

    let backend = CrosstermBackend::new(io::stderr());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(Duration::from_millis(250));
    let mut tui = Tui::new(terminal, events);

    tui.enter()?;
    let result = run(&mut app, &mut tui).await;
    tui.exit()?; // always runs, even if the loop failed

    result
}

async fn run(app: &mut App, tui: &mut Tui) -> Result<()> {
    // Hand a sender to background tasks (BLE etc.)
    ble_scanner::spawn_ble_scanner(tui.events.sender());

    while !app.exit {
        tui.draw(app)?;
        let event = tui.events.next().await?;
        update::update(app, event);
    }
    Ok(())
}
