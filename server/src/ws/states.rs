use core::str;
use std::sync::atomic::Ordering;

use mediasoup::producer::ProducerId;
use serde::{Deserialize, Serialize};

use crate::ws::client::Client;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum ScreenShareState {
    START,
    STOP,
    ACCEPT,
    REJECT,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ClientState {
    pub display_name: String,
    pub avatar: String,
    pub is_admin: bool,
    pub uuid: String,
    pub muted: bool,
    pub deafened: bool,
    pub is_force_muted: bool,
    pub is_force_deafened: bool,
    pub producer_id: Option<ProducerId>,
}

impl ClientState {
    pub async fn from_client(client: &Client) -> Self {
        let session = client.session().clone().unwrap();
        let producer = client.producer().read().await.clone();

        let mut producer_id: Option<ProducerId> = None;
        if let Some(producer) = producer {
            producer_id = Some(producer.id());
        }

        ClientState {
            display_name: session.display_name().clone(),
            avatar: session.avatar().clone(),
            is_admin: *session.is_admin(),
            producer_id,
            deafened: client.is_deafened().load(Ordering::Relaxed),
            muted: client.is_muted().load(Ordering::Relaxed),
            is_force_deafened: client.is_force_deafened().load(Ordering::Relaxed),
            is_force_muted: client.is_force_muted().load(Ordering::Relaxed),
            uuid: client.uuid().clone(),
        }
    }
}
