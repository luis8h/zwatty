use futures::StreamExt;
use libzwatty::ftms::ble_device::BleDevice;
use ratatui::crossterm::event::{
    Event as CrosstermEvent, EventStream, KeyEvent, KeyEventKind, MouseEvent,
};
use std::time::Duration;
use thiserror::Error;
use tokio::{
    sync::mpsc,
    task::JoinHandle,
    time::{self, MissedTickBehavior},
};

/// Events produced by your own async tasks (BLE, etc.).
#[derive(Debug)]
pub enum AppEvent {
    DevicesUpdated(Vec<BleDevice>),
    BleError(String),
}

/// Everything the main loop can receive.
#[derive(Debug)]
pub enum Event {
    Tick,
    Key(KeyEvent),
    Mouse(MouseEvent),
    Resize(u16, u16),
    App(AppEvent),
}

#[derive(Debug, Error)]
pub enum EventHandlerError {
    #[error("event channel closed")]
    ChannelClosed,
}

#[derive(Debug)]
pub struct EventHandler {
    sender: mpsc::UnboundedSender<Event>,
    receiver: mpsc::UnboundedReceiver<Event>,
    task: JoinHandle<()>,
}

impl EventHandler {
    pub fn new(tick_rate: Duration) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        let tx = sender.clone();

        let task = tokio::spawn(async move {
            let mut reader = EventStream::new();
            let mut tick = time::interval(tick_rate);
            tick.set_missed_tick_behavior(MissedTickBehavior::Skip);

            loop {
                let event = tokio::select! {
                    _ = tx.closed() => break,
                    _ = tick.tick() => Event::Tick,
                    maybe = reader.next() => match maybe {
                        Some(Ok(CrosstermEvent::Key(k))) if k.kind == KeyEventKind::Press => Event::Key(k),
                        Some(Ok(CrosstermEvent::Mouse(m))) => Event::Mouse(m),
                        Some(Ok(CrosstermEvent::Resize(w, h))) => Event::Resize(w, h),
                        Some(Ok(_)) => continue, // focus, paste, key release...
                        Some(Err(_)) | None => break,
                    },
                };
                if tx.send(event).is_err() {
                    break;
                }
            }
        });

        Self { sender, receiver, task }
    }

    /// Hand this to your BLE task so it can push `Event::App(..)` messages.
    pub fn sender(&self) -> mpsc::UnboundedSender<Event> {
        self.sender.clone()
    }

    pub async fn next(&mut self) -> Result<Event, EventHandlerError> {
        self.receiver.recv().await.ok_or(EventHandlerError::ChannelClosed)
    }
}

impl Drop for EventHandler {
    fn drop(&mut self) {
        self.task.abort();
    }
}
