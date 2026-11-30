use libzwatty::ftms::BleDeviceInfo;

#[derive(Debug, Default)]
pub struct App {
    pub exit: bool,
    pub devices: Vec<BleDeviceInfo>,
    pub status: Option<String>,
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
