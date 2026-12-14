use futures::future::join_all;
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
    task::{JoinHandle, JoinSet},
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

// TODO: add Connecting(id) event to let the frontend know (maybe to show a loading spinner)
#[derive(Debug)]
pub enum BleEvent {
    DevicesUpdated(Vec<BleDevice>),
    ScanStarted,
    ScanStopped,
    Error(ServiceError),
    Connected(BleDevice),
}

// TODO: maybe rename to Error so that it can be used with ble::Error (use thiserror::Error for the
// derive)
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

    #[error("BLE Connection timed out")]
    ConnectTimeout,
}

pub struct BleService {
    pub task: JoinHandle<()>,
    pub commands: mpsc::UnboundedSender<BleCommand>,
    pub events: mpsc::UnboundedReceiver<BleEvent>,
}

// TODO: maybe add a guard to connect so that connecting the same device twice (double click) gives
// an error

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

        // use joinset for automatic cleanup of tasks when the handle is dropped
        let mut tasks = JoinSet::new();

        // separate join set for poll (scanning) task -> pending check (at most one scan at a time)
        let mut poll_task = JoinSet::new();

        let task = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(1000));

            // WARN: i think the issue here is that only one command can be executed at a time.
            // something like connect can take a while. when sending start and stop command while
            // connecting this can lead to issues.
            // maybe add logging to library to check when those commands are executed, currently
            // they error in the tui
            // It can also cause blocking the ui because if a device is connecting, and the tui
            // calls connect again (which is blocking because of find_by_string) the ui does not
            // update any more. The question is if this should be even solved here and maybe rather
            // in the tui itself with a short lived handoff task
            'run: loop {
                tokio::select! {
                    c = command_stream.next() => {
                        // All command senders dropped => clean shutdown
                        let Some(c) = c else { break 'run; };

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
                                let adapter = adapter.clone();
                                let tx = event_tx.clone();
                                tasks.spawn(async move {
                                    let event = match tokio::time::timeout(
                                        Duration::from_secs(15),
                                        Self::connect_device(&adapter, id.as_ref()),
                                    ).await {
                                        Ok(Ok(device)) => BleEvent::Connected(device),
                                        Ok(Err(err))   => BleEvent::Error(err),
                                        Err(_)         => BleEvent::Error(ServiceError::ConnectTimeout),
                                    };

                                    // TODO: handle error here?
                                    let _ = tx.send(event);
                                });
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
                        let adapter = adapter.clone();
                        let tx = event_tx.clone();

                        poll_task.spawn(async move {
                            let event = match adapter.peripherals().await {
                                Ok(peripherals) => {
                                    let devices = join_all(peripherals.iter().map(BleDevice::load_from_peripheral)).await.into_iter().filter_map(|r| r.ok()).collect();
                                    BleEvent::DevicesUpdated(devices)
                                },
                                Err(err) => BleEvent::Error(ServiceError::BleError(err)),
                            };
                            // TODO: log/handle error
                            let _ = tx.send(event);
                        });
                    }
                    Some(res) = tasks.join_next(), if !tasks.is_empty() => {
                        if let Err(e) = res {
                            tracing::error!("join error: {:?}", e);
                        }
                    }
                    Some(res) = poll_task.join_next(), if !poll_task.is_empty() => {
                        if let Err(e) = res {
                            tracing::error!("polling join error: {:?}", e);
                        }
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

    pub async fn find_by_id_string(
        &self,
        id: impl Into<String>,
    ) -> Result<BleDevice, ServiceError> {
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
