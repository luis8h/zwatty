use libzwatty::ftms::BleDeviceInfo;
use ratatui::widgets::ListState;

#[derive(Debug, Default)]
pub struct App {
    pub exit: bool,
    pub devices: Vec<BleDeviceInfo>,
    pub status: Option<String>,
    pub device_list_state: ListState,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) {}

    pub fn exit(&mut self) {
        self.exit = true;
    }
}
