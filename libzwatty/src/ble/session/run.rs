use btleplug::{
    api::{Central as _, Peripheral as _},
    platform::{Adapter, Peripheral},
};
use tokio::sync::mpsc;
use tokio_stream::StreamExt as _;
use tokio_util::sync::CancellationToken;

use crate::ble::{
    DeviceId,
    session::{CloseReason, Error, SessionCmd, SessionEvent, SessionId},
};

pub async fn run_session(
    device_id: DeviceId,
    session_id: SessionId,
    session_tx: mpsc::Sender<SessionEvent>,
    adapter: Adapter,
    cancel: CancellationToken,
    mut cmd_rx: mpsc::Receiver<SessionCmd>,
) {
    let reason: CloseReason = async {
        let peripheral: Peripheral = match adapter.peripheral(device_id.as_ref()).await {
            Ok(peripheral) => peripheral,
            Err(btleplug::Error::DeviceNotFound) => return CloseReason::DeviceNotFound,
            Err(err) => return CloseReason::Error(Error::Ble(err)),
        };

        let mut notifications = match peripheral.notifications().await {
            Ok(notifications) => notifications,
            Err(err) => return CloseReason::Error(Error::Ble(err)),
        };

        let _ = session_tx.send(SessionEvent::SessionReady {
            device_id: device_id.clone(),
            session_id,
        });

        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    // TODO: log error
                    let _ = peripheral.disconnect().await;
                    return CloseReason::TokenCancelled;
                },
                Some(cmd) = cmd_rx.recv() => {
                    match cmd {
                        SessionCmd::Disconnect => {
                            // TODO: log error
                            let _ = peripheral.disconnect().await;
                            return CloseReason::ReceivedCloseCmd;
                        }
                    }
                }
                Some(nf) = notifications.next() => {
                    tracing::debug!("received notification: {:?}", nf)
                }
            }
        }
    }
    .await;

    // TODO: handle error (at least log)
    let _ = session_tx
        .send(SessionEvent::SessionClosed { device_id, reason })
        .await;
}
