use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::utils::config::Config;

mod users;
mod login;

pub fn routes(config: Config) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::path("api").and(
        users::route(config.clone()) // Users API
            .or(warp::any()
                .map(|| warp::reply::json(&json!({"status": 404, "message": "Not Found"})))), // API Not found
    )
}
