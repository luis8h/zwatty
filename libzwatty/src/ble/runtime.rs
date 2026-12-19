use crate::ble::{BleError, BleEvent, BleHandle, actor::BleActor};
use btleplug::{api::Manager as _, platform::Manager};

use tokio::{sync::mpsc, task::JoinHandle};

pub struct BleRuntime {
    task: JoinHandle<()>,
    pub handle: BleHandle,
    pub events: mpsc::UnboundedReceiver<BleEvent>,
}

impl BleRuntime {
    pub async fn spawn() -> Result<Self, BleError> {
        let (command_tx, command_rx) = mpsc::unbounded_channel();
        let (event_tx, event_rx) = mpsc::unbounded_channel();

        let manager = Manager::new().await?;
        let adapter = manager
            .adapters()
            .await?
            .into_iter()
            .next()
            .ok_or(BleError::NoAdapter)?;

        let task = tokio::spawn(async move {
            let actor = BleActor::new(adapter, event_tx);
            actor.run(command_rx).await;
        });

        Ok(Self {
            task,
            handle: BleHandle::new(command_tx),
            events: event_rx,
        })
    }

    pub fn abort(&self) {
        self.task.abort();
    }
}
