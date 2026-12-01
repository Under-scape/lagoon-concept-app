use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

pub fn route() -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::get()
        .and(warp::path!("me"))
        .and(warp::path::end())
        .map(|| warp::reply::json(&json!({"v" : 1})))
}
