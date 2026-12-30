use btleplug::{
    api::{Central as _, Peripheral as _},
    platform::{Adapter, Peripheral},
};
use tokio::sync::mpsc;
use tokio_stream::StreamExt as _;
use tokio_util::sync::CancellationToken;

use crate::ble::{
    DeviceId, DeviceSnapshot, Error, session::{CloseReason, SessionCmd, SessionEvent, SessionId, ftms::discover_streams},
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
            Err(err) => return CloseReason::Error(Error::Backend(err)),
        };

        if let Err(err) = peripheral.connect().await {
            return CloseReason::Error(Error::Backend(err));
        }

        if let Err(err) = peripheral.discover_services().await {
            return CloseReason::Error(Error::Backend(err));
        }

        let properties = match peripheral.properties().await {
            Ok(properties) => properties,
            Err(err) => return CloseReason::Error(Error::Backend(err)),
        };

        let mut notifications = match peripheral.notifications().await {
            Ok(notifications) => notifications,
            Err(err) => return CloseReason::Error(Error::Backend(err)),
        };

        let snapshot = DeviceSnapshot {
            id: device_id.clone(),
            name: properties.and_then(|p| p.local_name),
            streams: discover_streams(&peripheral).await,
        };

        // TODO: log error
        let _ = session_tx
            .send(SessionEvent::SessionReady {
                session_id,
                device: snapshot.clone(),
            })
            .await;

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
                        },
                        SessionCmd::Snapshot(tx) => {
                            // TODO: log error
                            let _ = tx.send(snapshot.clone());
                        }
                    }
                }
                Some(nf) = notifications.next() => {
                    tracing::debug!("received notification: {:?}", nf);
                }
            }
        }
    }
    .await;

    // TODO: handle error (at least log)
    // maybe send last event to frontend
    let _ = session_tx
        .send(SessionEvent::SessionClosed { device_id, reason })
        .await;
}
