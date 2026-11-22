use std::io;

use crossterm::event::{Event, EventStream, KeyCode, KeyEvent, KeyEventKind};
use futures::StreamExt;
use libzwatty::ftms::BleDeviceInfo;
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, List, Widget},
};

use crate::ble_scanner::AppEvent;

mod ble_scanner;

pub mod app;
pub mod event;
pub mod ui;
pub mod tui;
pub mod update;



#[tokio::main]
async fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = App::default().run(&mut terminal).await;
    ratatui::restore();
    result
}

#[derive(Debug, Default)]
pub struct App {
    exit: bool,
    devices: Vec<BleDeviceInfo>,
    status: Option<String>,
}

impl App {
    async fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<AppEvent>();
        ble_scanner::spawn_ble_scanner(tx);

        let mut events = EventStream::new();

        terminal.draw(|f| self.draw(f))?;

        while !self.exit {
            tokio::select! {
                maybe_event = events.next() => {
                    match maybe_event {
                        Some(Ok(Event::Key(key))) if key.kind == KeyEventKind::Press => {
                            self.handle_key_event(key);
                        },
                        Some(Ok(_)) => {},
                        Some(Err(e)) => return Err(e),
                        None => break,

                    }
                },
                Some(msg) = rx.recv() => {
                    match msg {
                        AppEvent::DevicesUpdated(mut devices) => {
                            devices.sort_unstable_by(|a, b| a.name.cmp(&b.name));
                            self.devices = devices;
                        },
                        AppEvent::BleError(err) => {
                            self.status = Some(err);
                        },
                    }
                }
            }

            terminal.draw(|frame| self.draw(frame))?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        List::new(self.devices.iter().map(|d| d.name.as_str()))
            .block(Block::bordered().title("Devices"))
            .render(area, buf);
    }
}
