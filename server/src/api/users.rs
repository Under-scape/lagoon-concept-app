use warp::{Filter, reject::Rejection, reply::Reply};

use crate::utils::config::Config;

pub mod me;

pub fn route(config: Config) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::path("users").and(me::route(config.clone()))
}
