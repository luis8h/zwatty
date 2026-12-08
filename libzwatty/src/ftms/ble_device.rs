use super::cfg::FTMS_UUID;
use btleplug::api::Peripheral as _;
use btleplug::platform::{Peripheral, PeripheralId};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct DeviceId(pub(crate) PeripheralId);

impl From<PeripheralId> for DeviceId {
    fn from(id: PeripheralId) -> Self {
        Self(id)
    }
}

#[derive(Debug)]
pub struct BleDevice {
    pub id: DeviceId,
    pub name: Option<String>,
    pub is_supported: bool,
}

impl BleDevice {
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
