use std::sync::mpsc::Sender;
use warp::Filter;
use futures_util::StreamExt;
use super::raw::{RawObservation, IdePayload};
use crate::telemetry::{AdkEvent, DevBus};

pub struct IdeServer;

impl IdeServer {
    pub fn start(tx: Sender<RawObservation>) {
        // ADK: IDE server does not hold a DevBus — observations flow through
        // the Brain's observation bus and are instrumented there.
        // Connection/disconnection events are emitted via a side-channel below.
        std::thread::Builder::new()
            .name("ide-server".to_string())
            .spawn(move || {
                let tx = tx.clone();
                let ws_route = warp::path("ws")
                    .and(warp::ws())
                    .map(move |ws: warp::ws::Ws| {
                        let tx = tx.clone();
                        ws.on_upgrade(move |socket| handle_connection(socket, tx))
                    });

                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();

                rt.block_on(async {
                    warp::serve(ws_route).run(([127, 0, 0, 1], 4821)).await;
                });
            })
            .expect("Failed to spawn ide server thread");
    }
}

async fn handle_connection(mut ws: warp::ws::WebSocket, tx: Sender<RawObservation>) {
    // Connection established — notify observers via a special IdeEvent
    let connect_payload = IdePayload {
        r#type: "ide_connected".to_string(),
        file: None, line: None, content: None,
        severity: None, message: None, command: None,
        stdout: None, stderr: None, exit_code: None,
    };
    let _ = tx.send(RawObservation::IdeEvent { payload: connect_payload });

    while let Some(result) = ws.next().await {
        match result {
            Ok(msg) => {
                if let Ok(text) = msg.to_str() {
                    if let Ok(payload) = serde_json::from_str::<IdePayload>(text) {
                        let _ = tx.send(RawObservation::IdeEvent { payload });
                    }
                }
            }
            Err(_) => {
                break;
            }
        }
    }

    // Disconnection — notify observers
    let disconnect_payload = IdePayload {
        r#type: "ide_disconnected".to_string(),
        file: None, line: None, content: None,
        severity: None, message: None, command: None,
        stdout: None, stderr: None, exit_code: None,
    };
    let _ = tx.send(RawObservation::IdeEvent { payload: disconnect_payload });
}
