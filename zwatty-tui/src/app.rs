use libzwatty::ble::{self, BleDevice};
use ratatui::widgets::ListState;

use crate::toasts::{Toast, ToastStack};

#[derive(Debug)]
pub struct BleDeviceWrapper {
    pub name: String,
    pub id: String,
    pub is_supported: bool,
    pub is_connected: bool,
}

impl From<BleDevice> for BleDeviceWrapper {
    fn from(value: BleDevice) -> Self {
        let mut name_str = value.name.unwrap_or("<unknown name>".into());
        if value.is_connected {
            name_str = format!("{} ✓", name_str)
        }

        Self {
            name: name_str,
            id: value.id.into(),
            is_supported: value.is_supported,
            is_connected: value.is_connected,
        }
    }
}

#[derive(Default)]
pub struct App {
    pub exit: bool,
    pub devices: Vec<BleDeviceWrapper>,
    pub status: Option<String>,
    pub device_list_state: ListState,
    pub filter_enabled: bool,
    pub scan_enabled: bool,
    pub toasts: ToastStack,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tick(&self) {}

    pub fn exit(&mut self) {
        self.exit = true;
    }

    pub fn get_selected_id(&self) -> Option<&str> {
        self.device_list_state
            .selected()
            .and_then(|i| self.devices.get(i))
            .map(|d| d.id.as_str())
    }

    pub fn add_ble_service_error(&mut self, err: ble::ServiceError) {
        self.toasts
            .push(Toast::new_err(format!("Ble Service Error: {:?}", err)));
    }
}
