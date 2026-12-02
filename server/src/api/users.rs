use serde::{Deserialize, Serialize};
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::utils::config::Config;

mod me;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SessionJwt {
    id: String,
    display_name: String,
    avatar: String,
    is_admin: bool
}

pub fn route(config: Config) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::path("users")
        .and(
            me::route(config.clone())
        )
}