use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::{sync::mpsc::UnboundedSender, time::timeout};
use uuid::Uuid;
use warp::filters::ws::{Message, WebSocket};

use crate::utils::{config::Config, logger};

const IDLE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Client {
    uuid: String,
    mpsc_tx: Option<UnboundedSender<Message>>,

    // State
    config: Config
}

impl Client {

    pub fn new(config: Config) -> Self {
        
        let uuid = Uuid::new_v4().to_string();

        Self {
            uuid,
            mpsc_tx: None,
            config
        }   
    }
    
    pub async fn handle_client(mut self, ws: WebSocket) {
        let (mut tx, mut rx) = ws.split();
        let (mpsc_tx, mut mpsc_rx) = tokio::sync::mpsc::unbounded_channel();
        self.mpsc_tx = Some(mpsc_tx);

        logger::log_info(&format!("New WebSocket connection ({})...", self.uuid.clone()));

        tokio::spawn(async move {
            while let Some(result) = mpsc_rx.recv().await {
                let _ = tx.send(result).await;
            }
        });

        while let Ok(Some(result)) = timeout(IDLE_TIMEOUT, rx.next()).await {
            match result {
                Ok(msg) => {
                    dbg!(msg);
                },
                Err(_) => break
            }
        }

        logger::log_info(&format!("Closing the connection ({})...", self.uuid.clone()));
    }
}