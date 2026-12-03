use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum WsRequestKind {
    Auth { jwt: String },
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
    Auth { success: bool },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WsResponse {
    #[serde(flatten)]
    pub kind: WsResponseKind,
    pub transaction_uuid: String,
}
