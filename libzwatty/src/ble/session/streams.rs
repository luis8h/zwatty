use uuid::Uuid;


// TODO: these variants are zwattys supported streams, but there should also be the possibility to
// use unsupported (custom) data streams
#[derive(Debug, Clone)]
pub enum StreamKind {
    HeartRate,
    Cadence,
    Power,
    Speed,
}

#[derive(Debug, Clone)]
pub struct CharacteristicKey {
    pub service_uuid: Uuid,
    pub characteristic_uuid: Uuid,
}

#[derive(Debug, Clone)]
pub struct StreamDescriptor {
    pub kind: StreamKind,
    pub source: CharacteristicKey,
}
