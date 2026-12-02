use jsonwebtoken::{DecodingKey, Validation, decode};
use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::{api::login::SessionJwt, utils::config::Config};

pub fn decode_jwt(config: Config, jwt: String) -> Option<SessionJwt> {
    let hash_salt = (*config.hash_salt()).clone();
    let decoded = decode::<SessionJwt>(
        &jwt,
        &DecodingKey::from_secret(hash_salt.as_ref()).unwrap(),
        &Validation::default(),
    );

    match decoded {
        Ok(v) => Some(v.claims),
        Err(_) => None,
    }
}

pub fn route(config: Config) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::get()
        .and(warp::path!("me"))
        .and(warp::header::optional("X-JWT"))
        .and(warp::path::end())
        .map(move |x_jwt: Option<String>| match x_jwt {
            Some(jwt) => {
                if let Some(session) = decode_jwt(config.clone(), jwt) {
                    let reply = warp::reply::json(&json!({"status": 200, "data": session}));
                    warp::reply::with_status(reply, warp::http::StatusCode::OK)
                } else {
                    let reply =
                        warp::reply::json(&json!({"status": 401, "message": "Jwt Invalid."}));
                    warp::reply::with_status(reply, warp::http::StatusCode::UNAUTHORIZED)
                }
            }
            None => {
                let reply = warp::reply::json(
                    &json!({"status": 400, "message": "You must provide a JWT."}),
                );
                warp::reply::with_status(reply, warp::http::StatusCode::BAD_REQUEST)
            }
        })
}
