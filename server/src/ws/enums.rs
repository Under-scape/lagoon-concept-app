use core::str;

use mediasoup::{
    consumer::ConsumerId,
    producer::ProducerId,
    transport::TransportId,
    types::{
        data_structures::{DtlsParameters, IceCandidate, IceParameters},
        rtp_parameters::{MediaKind, RtpCapabilities, RtpCapabilitiesFinalized, RtpParameters},
    },
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum ScreenShareState {
    START,
    STOP,
    ACCEPT,
    REJECT,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum WsRequestKind {
    Auth {
        jwt: String,
    },
    RtpCapabilities {},
    CreateTransport {
        is_producer: bool,
    },
    ConnectTransport {
        is_producer: bool,
        dtls_parameters: DtlsParameters,
    },
    Produce {
        kind: MediaKind,
        rtp_parameters: RtpParameters,
    },
    FetchClients {},
    Consume {
        producer_id: ProducerId,
        rtp_capabilities: RtpCapabilities,
    },
    SyncClientState {
        is_muted: bool,
        is_deafened: bool,
    },
    ScreenShare {
        action: ScreenShareState,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WsRequest {
    #[serde(flatten)]
    pub kind: WsRequestKind,
    pub transaction_uuid: String,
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

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum WsResponseKind {
    Auth {
        success: bool,
        uuid: Option<String>,
    },
    AddClient {
        client: ClientState,
    },
    FetchClients {
        clients: Vec<ClientState>,
    },
    RemoveClient {
        uuid: String,
    },
    RtpCapabilities {
        rtp_capabilities: RtpCapabilitiesFinalized,
    },
    CreateTransport {
        id: TransportId,
        ice_parameters: IceParameters,
        ice_candidates: Vec<IceCandidate>,
        dtls_parameters: DtlsParameters,
    },
    ConnectTransport {},
    Produce {
        id: ProducerId,
    },
    Consume {
        consumer_id: ConsumerId,
        kind: MediaKind,
        rtp_parameters: RtpParameters,
    },
    SyncClientState {
        client: ClientState,
    },
    ScreenShare {
        status: ScreenShareState,
        uuid: Option<String>,
        producer_id_screen_share: Option<ProducerId>,
        client_uuid: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WsResponse {
    #[serde(flatten)]
    pub kind: WsResponseKind,
    pub transaction_uuid: String,
}
