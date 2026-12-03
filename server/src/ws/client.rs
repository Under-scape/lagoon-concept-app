use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::{sync::mpsc::UnboundedSender, time::timeout};
use uuid::Uuid;
use warp::filters::ws::{Message, WebSocket};

use crate::{
    api::{login::SessionJwt, users::me::decode_jwt},
    utils::{
        config::Config,
        logger::{self, log_info},
    },
    ws::enums::{WsRequest, WsRequestKind, WsResponse, WsResponseKind},
};

const IDLE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Client {
    uuid: String,
    mpsc_tx: Option<UnboundedSender<Message>>,
    session: Option<SessionJwt>,

    // State
    config: Config,
}

impl Client {
    pub fn new(config: Config) -> Self {
        let uuid = Uuid::new_v4().to_string();

        Self {
            uuid,
            mpsc_tx: None,
            config,
            session: None,
        }
    }

    pub fn send(&self, message: WsResponse) {
        if let Some(mpsc_tx) = &self.mpsc_tx {
            let _ = mpsc_tx.send(Message::text(serde_json::to_string(&message).unwrap()));
        }
    }

    pub async fn handle_client(mut self, ws: WebSocket) {
        let (mut tx, mut rx) = ws.split();
        let (mpsc_tx, mut mpsc_rx) = tokio::sync::mpsc::unbounded_channel();
        self.mpsc_tx = Some(mpsc_tx);

        logger::log_info(&format!(
            "New WebSocket connection ({})...",
            self.uuid.clone()
        ));

        tokio::spawn(async move {
            while let Some(result) = mpsc_rx.recv().await {
                let _ = tx.send(result).await;
            }
        });

        while let Ok(Some(result)) = timeout(IDLE_TIMEOUT, rx.next()).await {
            match result {
                Ok(msg) => {
                    if let Ok(message) = msg.to_str() {
                        let req: Result<WsRequest, serde_json::Error> =
                            serde_json::from_str(message);

                        if let Ok(req) = req {
                            let uuid = req.transaction_uuid;

                            let breakable = match req.kind {
                                WsRequestKind::Auth { jwt } => {
                                    let session = decode_jwt(self.config.clone(), jwt);
                                    if let Some(session) = session {
                                        log_info(&format!(
                                            "User logged in as {} ({}).",
                                            session.display_name().clone(),
                                            self.uuid.clone()
                                        ));
                                        self.session = Some(session);

                                        self.send(WsResponse {
                                            kind: WsResponseKind::Auth { success: true },
                                            transaction_uuid: uuid.clone(),
                                        });
                                        false
                                    } else {
                                        log_info(&format!("Login failed. ({})", self.uuid.clone()));
                                        self.send(WsResponse {
                                            kind: WsResponseKind::Auth { success: false },
                                            transaction_uuid: uuid.clone(),
                                        });
                                        true
                                    }
                                }
                            };

                            if breakable {
                                break;
                            }
                        }
                    } else {
                        break;
                    }
                }
                Err(_) => break,
            };
        }

        logger::log_info(&format!(
            "Closing the connection ({})...",
            self.uuid.clone()
        ));
    }
}
