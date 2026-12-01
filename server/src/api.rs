use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

mod users;

pub fn routes() -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::path("api")
        .and(
            users::route() // Users API
            .or(warp::any().map(|| warp::reply::json(&json!({"status": 404, "message": "Not Found"})))) // API Not found
        )
}