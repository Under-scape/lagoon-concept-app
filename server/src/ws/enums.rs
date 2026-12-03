use mediasoup::{
    transport::TransportId,
    types::{
        data_structures::{DtlsParameters, IceCandidate, IceParameters},
        rtp_parameters::RtpCapabilitiesFinalized,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum WsRequestKind {
    Auth { jwt: String },
    RtpCapabilities {},
    CreateTransport { is_producer: bool },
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
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WsResponse {
    #[serde(flatten)]
    pub kind: WsResponseKind,
    pub transaction_uuid: String,
}
