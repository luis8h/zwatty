use btleplug::api::{CharPropFlags, Peripheral as _};
use btleplug::platform::Peripheral;
use uuid::Uuid;

use crate::ble::cfg::FTMS_UUID;
use crate::ble::session::{CharacteristicKey, StreamDescriptor, StreamKind};

const INDOOR_BIKE_DATA: Uuid = Uuid::from_u128(0x00002ad2_0000_1000_8000_00805f9b34fb);

const FITNESS_MACHINE_FEATURE: Uuid = Uuid::from_u128(0x00002acc_0000_1000_8000_00805f9b34fb);

// discover_services() needs to be called on the peripheral before this function works
pub(super) async fn discover_streams(peripheral: &Peripheral) -> Vec<StreamDescriptor> {
    let Some(service) = peripheral
        .services()
        .into_iter()
        .find(|s| s.uuid == FTMS_UUID)
    else {
        return Vec::new();
    };

    let has_indoor_bike_data = service
        .characteristics
        .iter()
        .any(|c| c.uuid == INDOOR_BIKE_DATA && c.properties.contains(CharPropFlags::NOTIFY));

    if !has_indoor_bike_data {
        // device does not use any supported streams
        return Vec::new();
    }

    let feature = service
        .characteristics
        .iter()
        .find(|c| c.uuid == FITNESS_MACHINE_FEATURE && c.properties.contains(CharPropFlags::READ));

    let features = match feature {
        Some(characteristic) => match peripheral.read(characteristic).await {
            Ok(bytes) => machine_feature_bits(&bytes),
            Err(error) => {
                tracing::debug!(%error, "could not read Fitness Machine Feature");
                None
            }
        },
        None => None,
    };

    describe_indoor_bike_streams(features)
}

fn machine_feature_bits(bytes: &[u8]) -> Option<u32> {
    let bytes: [u8; 8] = bytes.try_into().ok()?;
    let [a, b, c, d, ..] = bytes;
    Some(u32::from_le_bytes([a, b, c, d]))
}

fn describe_indoor_bike_streams(features: Option<u32>) -> Vec<StreamDescriptor> {
    use super::StreamKind::{Cadence, HeartRate, Power, Speed};

    const OPTIONAL: [(u32, StreamKind); 3] =
        [(1 << 1, Cadence), (1 << 14, Power), (1 << 10, HeartRate)];

    let describe = |kind| StreamDescriptor {
        kind,
        source: CharacteristicKey {
            service_uuid: FTMS_UUID,
            characteristic_uuid: INDOOR_BIKE_DATA,
        },
    };

    let mut streams = Vec::with_capacity(1 + OPTIONAL.len());
    streams.push(describe(Speed));

    if let Some(bits) = features {
        for (mask, kind) in OPTIONAL {
            if bits & mask != 0 {
                streams.push(describe(kind));
            }
        }
    }

    streams
}
