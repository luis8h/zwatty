use libzwatty::ble::BleDevice;
use ratatui::widgets::ListState;

#[derive(Debug)]
pub struct BleDeviceWrapper {
    pub name: String,
    pub id: String,
    pub is_supported: bool,
}

impl From<BleDevice> for BleDeviceWrapper {
    fn from(value: BleDevice) -> Self {
        Self {
            name: value.name.unwrap_or("<unknown name>".into()),
            id: value.id.into(),
            is_supported: value.is_supported,
        }
    }
}

#[derive(Debug, Default)]
pub struct App {
    pub exit: bool,
    pub devices: Vec<BleDeviceWrapper>,
    pub status: Option<String>,
    pub device_list_state: ListState,
    pub filter_enabled: bool,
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
