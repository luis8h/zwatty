use std::{io, time::Duration};

use color_eyre::Result;
use libzwatty::ble::BleService;
use ratatui::{Terminal, backend::CrosstermBackend};

pub mod app;
pub mod event;
pub mod tui;
pub mod ui;
pub mod update;
mod toasts;
mod logging;

use app::App;
use event::EventHandler;
use tui::Tui;

use crate::event::AppEvent;
use crate::event::Event;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    logging::init_logging()?;
    tracing::info!("Starting application");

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
    let mut ble = BleService::spawn().await.expect("ble service failed");

    let result: Result<()> = async {
        loop {
            tui.draw(app)?;

            let event = tokio::select! {
                event = tui.events.next() => event?,
                event = ble.events.recv() => {
                    match event {
                        Some(event) => Event::App(AppEvent::Ble(event)),
                        None => break, // TODO: handle this case properly
                    }
                }
            };
            // NOTE: use only short async tasks in update (longer ones need to be offloaded into a
            // short lived tokio task)
            update::update(app, event, &ble).await;

            if app.exit {
                break;
            }
        }

        Ok(())
    }
    .await;

    result
}
