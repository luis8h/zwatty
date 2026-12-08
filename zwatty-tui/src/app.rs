use libzwatty::ftms::ble_device::BleDevice;
use ratatui::widgets::ListState;

#[derive(Debug, Default)]
pub struct App {
    pub exit: bool,
    pub devices: Vec<BleDevice>,
    pub status: Option<String>,
    pub device_list_state: ListState,
    pub filter_supported: bool,
    pub scan_enabled: bool,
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
