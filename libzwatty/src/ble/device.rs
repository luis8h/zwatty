use crate::ble::DeviceHandle;
use crate::ble::session::StreamDescriptor;

use super::cfg::FTMS_UUID;
use btleplug::api::Peripheral as _;
use btleplug::platform::{Peripheral, PeripheralId};

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct DeviceId(pub(crate) PeripheralId);

impl From<PeripheralId> for DeviceId {
    fn from(id: PeripheralId) -> Self {
        Self(id)
    }
}

impl From<DeviceId> for PeripheralId {
    fn from(id: DeviceId) -> PeripheralId {
        id.0
    }
}

impl From<DeviceId> for String {
    fn from(value: DeviceId) -> Self {
        value.0.to_string()
    }
}

impl AsRef<PeripheralId> for DeviceId {
    fn as_ref(&self) -> &PeripheralId {
        &self.0
    }
}

#[derive(Debug)]
pub struct DiscoveredDevice {
    pub id: DeviceId,
    pub name: Option<String>,
    pub is_supported: bool,
}

impl DiscoveredDevice {
    pub async fn load_from_peripheral(value: &Peripheral) -> Result<Self, btleplug::Error> {
        let props = value.properties().await?;
        let supports_ftms = props
            .as_ref()
            .map(|p| p.services.contains(&FTMS_UUID))
            .unwrap_or(false);

        Ok(Self {
            id: value.id().into(),
            name: props.and_then(|p| p.local_name),
            is_supported: supports_ftms,
        })
    }
}

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub id: DeviceId,
    pub name: Option<String>,
    pub streams: Vec<StreamDescriptor>,
}

pub struct ConnectedSession {
    pub snapshot: DeviceSnapshot,
    pub handle: DeviceHandle,
}
