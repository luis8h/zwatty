use std::time::Duration;

use btleplug::api::{Central, Peripheral as _};
use btleplug::platform::{Peripheral, PeripheralId};
use btleplug::{api::ScanFilter, platform::Adapter};
use futures::future::join_all;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::{sync::mpsc, task::JoinSet};

use crate::ble::BleDevice;
use crate::ble::{BleCommand, BleError, BleEvent, cfg::POLL_INTERVALL};

pub struct BleActor {
    adapter: Adapter,
    event_tx: mpsc::UnboundedSender<BleEvent>,
    scanning: bool,
    tasks: JoinSet<()>,
    poll_task: JoinSet<()>,
}

// TODO: maybe put other async methods like resolve by string into tasks too so that it does not block
//
// TODO: maybe add a guard to connect so that connecting the same device twice (double click) gives
// an error -> so that the frontend can ignore it or handle it properly
impl BleActor {
    pub fn new(adapter: Adapter, event_tx: mpsc::UnboundedSender<BleEvent>) -> Self {
        Self {
            adapter,
            event_tx,
            scanning: false,
            tasks: JoinSet::new(),
            poll_task: JoinSet::new(),
        }
    }

    pub async fn run(mut self, mut commands: UnboundedReceiver<BleCommand>) {
        let mut interval = tokio::time::interval(POLL_INTERVALL);

        loop {
            tokio::select! {
                c = commands.recv() => {
                    let Some(c) = c else { break };
                    if !self.handle_command(c).await {
                        break
                    }
                }
                // TODO: currently this uses simple polling -> could be changed to use btleplugs event stream later
                _ = interval.tick(), if self.scanning && self.poll_task.is_empty() => {
                    self.poll_devices();
                }
                Some(res) = self.tasks.join_next(), if !self.tasks.is_empty() => {
                    if let Err(e) = res {
                        tracing::error!("join error: {:?}", e);
                    }
                }
                Some(res) = self.poll_task.join_next(), if !self.poll_task.is_empty() => {
                    if let Err(e) = res {
                        tracing::error!("polling join error: {:?}", e);
                    }
                }
            }
        }

        let _ = self.adapter.stop_scan().await;
    }

    fn poll_devices(&mut self) {
        let adapter = self.adapter.clone();
        let tx = self.event_tx.clone();

        self.poll_task.spawn(async move {
            let event = match adapter.peripherals().await {
                Ok(peripherals) => {
                    let devices = join_all(peripherals.iter().map(BleDevice::load_from_peripheral))
                        .await
                        .into_iter()
                        .filter_map(|r| r.ok())
                        .collect();
                    BleEvent::DevicesUpdated(devices)
                }
                Err(err) => BleEvent::Error(BleError::BleError(err)),
            };
            // TODO: log/handle error
            let _ = tx.send(event);
        });
    }

    async fn handle_command(&mut self, command: BleCommand) -> bool {
        match command {
            BleCommand::StartScan => self.set_scanning(true).await,
            BleCommand::StopScan => self.set_scanning(false).await,
            BleCommand::Connect(id) => {
                let adapter = self.adapter.clone();
                let tx = self.event_tx.clone();
                self.tasks.spawn(async move {
                    let event = match tokio::time::timeout(
                        Duration::from_secs(15),
                        Self::connect_device(&adapter, id.as_ref()),
                    )
                    .await
                    {
                        Ok(Ok(device)) => BleEvent::Connected(device),
                        Ok(Err(err)) => BleEvent::Error(err),
                        Err(_) => BleEvent::Error(BleError::ConnectTimeout),
                    };

                    // TODO: handle error here?
                    let _ = tx.send(event);
                });

                true
            }
            BleCommand::ResolveByString { id, respond_to } => {
                let device: Result<BleDevice, BleError> =
                    match Self::resolve_peripheral_by_str(&self.adapter, &id).await {
                        Some(peripheral) => BleDevice::load_from_peripheral(&peripheral)
                            .await
                            .map_err(BleError::from),
                        None => Err(BleError::DeviceNotFound),
                    };

                // TODO: logging could be introduced here
                let _ = respond_to.send(device);

                true
            }
        }
    }

    fn send_event(&self, event: BleEvent) -> bool {
        if self.event_tx.send(event).is_err() {
            // TODO: add logging
            // tracing::debug!("BleEvent receiver dropped; stopping BLE command loop");
            return false;
        }
        true
    }

    async fn set_scanning(&mut self, enable: bool) -> bool {
        let res = if enable {
            self.adapter.start_scan(ScanFilter::default()).await
        } else {
            self.adapter.stop_scan().await
        };

        let event = match res {
            Ok(()) => {
                self.scanning = enable;
                if enable {
                    BleEvent::ScanStarted
                } else {
                    BleEvent::ScanStopped
                }
            }
            Err(err) => BleEvent::Error(BleError::BleError(err)),
        };

        self.send_event(event)
    }

    async fn connect_device(adapter: &Adapter, id: &PeripheralId) -> Result<BleDevice, BleError> {
        let peripheral = adapter.peripheral(id).await?;
        peripheral.connect().await?;
        Ok(BleDevice::load_from_peripheral(&peripheral).await?)
    }

    async fn resolve_peripheral_by_str(adapter: &Adapter, target_id: &str) -> Option<Peripheral> {
        adapter
            .peripherals()
            .await
            .ok()?
            .into_iter()
            .find(|p| p.id().to_string() == target_id)
    }
}
