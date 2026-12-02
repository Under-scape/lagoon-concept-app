use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

pub fn route() -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::get()
        .and(warp::path!("me"))
        .and(warp::header::optional("X-JWT"))
        .and(warp::path::end())
        .map(|x_jwt: Option<String>| {
            match x_jwt {
                Some(jwt) => {
                    
                    let reply = warp::reply::json(&json!({"x_jwt": jwt}));
                    warp::reply::with_status(reply, warp::http::StatusCode::OK)
                }
                None => {
                    let reply = warp::reply::json(&json!({"status": 400, "message": "You must provide a JWT."}));
                    warp::reply::with_status(reply, warp::http::StatusCode::BAD_REQUEST)
                }
            }
        })
}
