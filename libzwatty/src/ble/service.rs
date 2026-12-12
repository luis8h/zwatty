use std::time::Duration;

use crate::ble::DeviceId;
use btleplug::{
    api::{Central, Manager as _, Peripheral as _, ScanFilter},
    platform::{Adapter, Manager, Peripheral, PeripheralId},
};

use super::BleDevice;
use futures::StreamExt;
use thiserror::Error;
use tokio::{
    sync::{mpsc, oneshot},
    task::JoinHandle,
};
use tokio_stream::wrappers::UnboundedReceiverStream;

pub enum BleCommand {
    StartScan,
    StopScan,
    Connect(DeviceId),
    ResolveByString {
        id: String,
        respond_to: oneshot::Sender<Result<BleDevice, ServiceError>>,
    },
}

#[derive(Debug)]
pub enum BleEvent {
    DevicesUpdated(Vec<BleDevice>),
    ScanStarted,
    ScanStopped,
    Error(ServiceError),
    Connected(BleDevice),
}

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("Ble Error: {0}")]
    BleError(#[from] btleplug::Error),

    #[error("No ble Adapter")]
    NoAdapter,

    #[error("Device not found")]
    DeviceNotFound,

    #[error("BLE service task is no longer running")]
    ServiceClosed(#[from] tokio::sync::mpsc::error::SendError<BleCommand>),

    #[error("BLE service dropped response channel before replying")]
    ResponseDropped(#[from] tokio::sync::oneshot::error::RecvError),
}

pub struct BleService {
    pub task: JoinHandle<()>,
    pub commands: mpsc::UnboundedSender<BleCommand>,
    pub events: mpsc::UnboundedReceiver<BleEvent>,
}

// NOTE: maybe also put the adapter creation into the tokio task and avoid making the method async
// -> would require some kind of error event if the adapter creation fails (would remove the result
// type on the method)
impl BleService {
    pub async fn spawn() -> Result<Self, ServiceError> {
        let (command_tx, command_rx) = mpsc::unbounded_channel();
        let (event_tx, event_rx) = mpsc::unbounded_channel();

        let manager = Manager::new().await?;
        let adapters = manager.adapters().await?;
        let adapter = adapters.into_iter().next().ok_or(ServiceError::NoAdapter)?; // use first adapter

        let mut scanning = false;

        let mut command_stream = UnboundedReceiverStream::new(command_rx);

        let task = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(1000));

            'run: loop {
                tokio::select! {
                    Some(c) = command_stream.next() => {
                        match c {
                            BleCommand::StartScan => {
                                let event = match adapter.start_scan(ScanFilter::default()).await {
                                    Err(err) => BleEvent::Error(ServiceError::BleError(err)),
                                    Ok(_) => {
                                        scanning = true;
                                        BleEvent::ScanStarted
                                    },
                                };
                                if !Self::send_event(&event_tx, event) {
                                    break 'run;
                                }
                            },
                            BleCommand::StopScan => {
                                let event = match adapter.stop_scan().await {
                                    Err(err) => BleEvent::Error(ServiceError::BleError(err)),
                                    Ok(_) => {
                                        scanning = false;
                                        BleEvent::ScanStopped
                                    },
                                };
                                if !Self::send_event(&event_tx, event) {
                                    break 'run;
                                }
                            },
                            BleCommand::Connect(id) => {
                                let event = match Self::connect_device(&adapter, id.as_ref()).await {
                                    Ok(device) => {BleEvent::Connected(device)},
                                    Err(err) => {BleEvent::Error(err)},
                                };

                                if !Self::send_event(&event_tx, event) {
                                    break 'run;
                                }
                            },
                            BleCommand::ResolveByString{id, respond_to} => {
                                let device: Result<BleDevice, ServiceError> = match Self::resolve_peripheral_by_str(&adapter, &id).await {
                                    Some(peripheral) => {
                                        BleDevice::load_from_peripheral(&peripheral).await.map_err(ServiceError::from)
                                    }
                                    None => Err(ServiceError::DeviceNotFound),
                                };

                                // TODO: logging could be introduced here
                                let _ = respond_to.send(device);
                            }
                        }
                    }
                    // TODO: currently this uses simple polling -> could be changed to use btle
                    // plugs event stream later
                    _ = interval.tick(), if scanning => {
                        let event = match adapter.peripherals().await {
                            Ok(peripherals) => {
                                let mut devices: Vec<BleDevice> = Vec::with_capacity(peripherals.len());

                                for peripheral in &peripherals {
                                    // TODO: think about how an error could be handled here properly
                                    // (maybe at least return one from the library and let the
                                    // frontend decide what to do with it)
                                    if let Ok(info) = BleDevice::load_from_peripheral(peripheral).await {
                                        devices.push(info);
                                    };
                                }

                                BleEvent::DevicesUpdated(devices)
                            },
                            Err(err) => BleEvent::Error(ServiceError::BleError(err)),
                        };
                        if !Self::send_event(&event_tx, event) {
                            break 'run;
                        };
                    }
                };
            }

            // clean up after event receiver got dropped
            let _ = adapter.stop_scan().await;
        });

        Ok(BleService {
            task,
            commands: command_tx,
            events: event_rx,
        })
    }

    fn send_event(tx: &mpsc::UnboundedSender<BleEvent>, event: BleEvent) -> bool {
        if tx.send(event).is_err() {
            // TODO: add logging
            // tracing::debug!("BleEvent receiver dropped; stopping BLE command loop");
            return false;
        }
        true
    }

    async fn connect_device(
        adapter: &Adapter,
        id: &PeripheralId,
    ) -> Result<BleDevice, ServiceError> {
        let peripheral = adapter.peripheral(id).await?;
        peripheral.connect().await?;
        Ok(BleDevice::load_from_peripheral(&peripheral).await?)
    }

    pub async fn find_by_id_string(&self, id: impl Into<String>) -> Result<BleDevice, ServiceError> {
        let (tx, rx) = oneshot::channel();
        let cmd = BleCommand::ResolveByString {
            id: id.into(),
            respond_to: tx,
        };
        self.commands.send(cmd)?;
        rx.await?
    }

    async fn resolve_peripheral_by_str(adapter: &Adapter, target_id: &str) -> Option<Peripheral> {
        let peripherals = adapter.peripherals().await.ok()?;
        for p in peripherals {
            if p.id().to_string() == target_id {
                return Some(p);
            }
        }
        None
    }
}
