use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::{
    mediasoup::manager::MediaSoupManager, plugins::manager::PluginManager, utils::config::Config,
};

pub mod login;
pub mod proxy;
pub mod room;
pub mod users;

pub fn routes(
    config: Config,
    mediasoup_manager: MediaSoupManager,
    pm: PluginManager,
) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::path("api").and(
        users::route(config.clone()) // Users API
            .or(login::route(config.clone()))
            .or(room::route(
                config.clone(),
                mediasoup_manager.clone(),
                pm.clone(),
            ))
            .or(proxy::route())
            .or(warp::any()
                .map(|| warp::reply::json(&json!({"status": 404, "message": "Not Found"})))), // API Not found
    )
}
