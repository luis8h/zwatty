use std::collections::HashMap;

use btleplug::api::{Central, Peripheral as _};
use btleplug::platform::Peripheral;
use btleplug::{api::ScanFilter, platform::Adapter};
use futures::future::join_all;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::{sync::mpsc, task::JoinSet};

use crate::ble::session::{SessionEvent, SessionHandle, SessionIdGen};
use crate::ble::{BleCommand, BleError, Event, cfg::POLL_INTERVALL};
use crate::ble::{DeviceId, DiscoveredDevice};

pub const SESSION_EVENT_BUFFER_SIZE: usize = 128;

pub struct BleActor {
    adapter: Adapter,
    event_tx: mpsc::UnboundedSender<Event>,
    scanning: bool,
    tasks: JoinSet<()>,
    poll_task: JoinSet<()>,
    sessions: HashMap<DeviceId, SessionHandle>,
    session_id_gen: SessionIdGen,
    session_tx: mpsc::Sender<SessionEvent>,
    session_rx: mpsc::Receiver<SessionEvent>,
}

// TODO: API REDESIGN: dont make the frontend send commands, but rather let it call commands
// (similar to find by string). But internally map to commands. (see pi chat) -> still keep events
// channel public (only remove commands)
// -> might need switch to CmdResponse and Event (Events should be pure without command responses)
// -> or this might even not be needed because the response of the channel can just be the value
// directly (like in the device_handle)

// TODO: maybe put other async methods like resolve by string into tasks too so that it does not block
//
// TODO: maybe add a guard to connect so that connecting the same device twice (double click) gives
// an error -> so that the frontend can ignore it or handle it properly
impl BleActor {
    pub fn new(adapter: Adapter, event_tx: mpsc::UnboundedSender<Event>) -> Self {
        let (session_tx, session_rx) = mpsc::channel(SESSION_EVENT_BUFFER_SIZE);

        Self {
            adapter,
            event_tx,
            scanning: false,
            tasks: JoinSet::new(),
            poll_task: JoinSet::new(),
            sessions: HashMap::new(),
            session_id_gen: SessionIdGen::default(),
            session_tx,
            session_rx,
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
                Some(se) = self.session_rx.recv() => {
                    self.handle_session_event(se);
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
                    let devices = join_all(
                        peripherals
                            .iter()
                            .map(DiscoveredDevice::load_from_peripheral),
                    )
                    .await
                    .into_iter()
                    .filter_map(|r| r.ok())
                    .collect();
                    Event::DevicesUpdated(devices)
                }
                Err(err) => Event::Error(BleError::BleError(err)),
            };
            // TODO: log/handle error
            let _ = tx.send(event);
        });
    }

    fn handle_session_event(&mut self, event: SessionEvent) {
        match event {
            SessionEvent::SessionClosed {
                device_id,
                reason: _,
            } => {
                // TODO: maybe additional handling here (e.g. send reason to ext event)
                self.sessions.remove(&device_id);
            }
            SessionEvent::SessionReady {
                device,
                session_id: _,
            } => {
                let Some(handle) = self.sessions.get(&device.id) else {
                    // TODO: log error (should never happen) -> only with very
                    // fast disconnect maybe?
                    return;
                };

                // TODO: handle error
                let _ = self.event_tx.send(Event::DeviceConnected {
                    device,
                    handle: handle.device.clone(),
                });
            }
        }
    }

    async fn handle_command(&mut self, command: BleCommand) -> bool {
        match command {
            BleCommand::StartScan => self.set_scanning(true).await,
            BleCommand::StopScan => self.set_scanning(false).await,
            BleCommand::Connect(id) => {
                // only one session per device allowed
                if self.sessions.contains_key(&id) {
                    return true;
                }

                let handle = SessionHandle::spawn(
                    id.clone(),
                    self.session_id_gen.next_id(),
                    self.session_tx.clone(),
                    self.adapter.clone(),
                );
                self.sessions.insert(id, handle);

                // TODO: emit event with new list of connected devices so that the ui can hide the
                // connected devices from the scanners list somehow

                true

                // let adapter = self.adapter.clone();
                // let tx = self.event_tx.clone();
                // self.tasks.spawn(async move {
                //     let event = match tokio::time::timeout(
                //         Duration::from_secs(15),
                //         Self::connect_device(&adapter, id.as_ref()),
                //     )
                //     .await
                //     {
                //         Ok(Ok(device)) => BleEvent::Connected(device),
                //         Ok(Err(err)) => BleEvent::Error(err),
                //         Err(_) => BleEvent::Error(BleError::ConnectTimeout),
                //     };
                //
                //     // TODO: handle error here?
                //     let _ = tx.send(event);
                // });
                //
                // true
            }
            BleCommand::ResolveByString { id, respond_to } => {
                let device: Result<DiscoveredDevice, BleError> =
                    match Self::resolve_peripheral_by_str(&self.adapter, &id).await {
                        Some(peripheral) => DiscoveredDevice::load_from_peripheral(&peripheral)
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

    fn send_event(&self, event: Event) -> bool {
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
                    Event::ScanStarted
                } else {
                    Event::ScanStopped
                }
            }
            Err(err) => Event::Error(BleError::BleError(err)),
        };

        self.send_event(event)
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
