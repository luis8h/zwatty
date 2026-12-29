use btleplug::platform::Adapter;
use tokio::{sync::mpsc, task};
use tokio_util::sync::CancellationToken;

use crate::ble::{
    DeviceHandle, DeviceId, session::{
        SessionCmd, SessionEvent, SessionId, cfg::SESSION_CMD_BUFFER_SIZE, run::run_session,
    },
};

pub struct SessionHandle {
    pub session_id: SessionId,
    pub cancel: CancellationToken,
    pub cmd_tx: mpsc::Sender<SessionCmd>,
    pub device: DeviceHandle,
}

impl SessionHandle {
    pub fn spawn(
        device_id: DeviceId,
        session_id: SessionId,
        session_tx: mpsc::Sender<SessionEvent>,
        adapter: Adapter,
    ) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel(SESSION_CMD_BUFFER_SIZE);
        let cancel = CancellationToken::new();

        let handle = Self {
            session_id,
            cancel: cancel.clone(),
            cmd_tx: cmd_tx.clone(),
            device: DeviceHandle::new(cmd_tx),
        };

        // spawn in separate task because connect can take some tame, but the handle
        // should be added to the sessions map instantly to avoid having multiple sessions for one device
        task::spawn(run_session(
            device_id, session_id, session_tx, adapter, cancel, cmd_rx,
        ));

        handle
    }
}
