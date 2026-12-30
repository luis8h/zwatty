use libzwatty::ble::{self, DeviceId, DiscoveredDevice};
use ratatui::widgets::ListState;

use crate::toasts::{Toast, ToastStack};

#[derive(Debug)]
pub struct BleDeviceWrapper {
    pub name: String,
    pub id: DeviceId,
    pub is_supported: bool,
}

impl From<DiscoveredDevice> for BleDeviceWrapper {
    fn from(value: DiscoveredDevice) -> Self {
        let name_str = value.name.unwrap_or("<unknown name>".into());
        Self {
            name: name_str,
            id: value.id.into(),
            is_supported: value.is_supported,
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

    pub fn selected_device_id(&self) -> Option<&DeviceId> {
        let row = self.device_list_state.selected()?;
        visible_devices(&self.devices, self.filter_enabled)
            .nth(row)
            .map(|device| &device.id)
    }

    pub fn restore_selection(&mut self, id: Option<&DeviceId>) {
        let row = id.and_then(|id| {
            visible_devices(&self.devices, self.filter_enabled).position(|device| &device.id == id)
        });
        self.device_list_state.select(row);
    }

    pub fn add_ble_service_error(&mut self, err: ble::Error) {
        self.toasts
            .push(Toast::new_err(format!("Ble Service Error: {:?}", err)));
    }
}

pub fn visible_devices(
    devices: &[BleDeviceWrapper],
    filter_enabled: bool,
) -> impl Iterator<Item = &BleDeviceWrapper> {
    devices
        .iter()
        .filter(move |device| !filter_enabled || device.is_supported)
}
