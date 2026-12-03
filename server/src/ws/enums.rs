use mediasoup::{
    consumer::ConsumerId, producer::ProducerId, transport::TransportId, types::{
        data_structures::{DtlsParameters, IceCandidate, IceParameters}, rtp_parameters::{MediaKind, RtpCapabilities, RtpCapabilitiesFinalized, RtpParameters},
    },
};
use serde::{Deserialize, Serialize};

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
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WsRequest {
    #[serde(flatten)]
    pub kind: WsRequestKind,
    pub transaction_uuid: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum WsResponseKind {
    Auth {
        success: bool,
    },
    AddClient {
        display_name: String,
        avatar: String,
        is_admin: bool,
        uuid: String,
    },
    FetchClients {
        display_name: String,
        avatar: String,
        is_admin: bool,
        uuid: String,
        producer_id: ProducerId
    },
    AddProducerId {
        id: ProducerId,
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
        id: ProducerId
    },
    Consume {
        consumer_id: ConsumerId,
        kind: MediaKind,
        rtp_parameters: RtpParameters,
    },
    SyncClientState {
        is_force_muted: bool,
        is_force_deafened: bool,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WsResponse {
    #[serde(flatten)]
    pub kind: WsResponseKind,
    pub transaction_uuid: String,
}
