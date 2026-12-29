use std::time::Duration;

use uuid::Uuid;

pub const FTMS_UUID: Uuid = Uuid::from_u128(0x00001826_0000_1000_8000_00805f9b34fb);

pub const POLL_INTERVALL: Duration = Duration::from_millis(1000);

pub const SESSION_CMD_BUFFER_SIZE: usize = 32;

// const INDOOR_BIKE_DATA_UUID: Uuid = Uuid::from_u128(0x00002ad2_0000_1000_8000_00805f9b34fb);
