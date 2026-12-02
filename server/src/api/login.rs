use getset::Getters;
use jiff::{Timestamp, ToSpan};
use jsonwebtoken::EncodingKey;
use serde::{Deserialize, Serialize};
use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::utils::config::Config;

#[derive(Debug, Deserialize, Serialize)]
struct LoginBody {
    id: String,
    password: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Getters)]
#[getset(get = "pub")]
pub struct SessionJwt {
    id: String,
    display_name: String,
    avatar: String,
    is_admin: bool,
    exp: i64,
}

pub fn route(config: Config) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::post()
        .and(warp::path!("login"))
        .and(warp::path::end())
        .and(warp::body::json())
        .map(move |body: LoginBody| {
            let yaml_config = (*config.yaml_config()).clone();

            let reply_refused =
                warp::reply::json(&json!({"status": 401, "message": "ID or Password Incorrect."}));
            let refused =
                warp::reply::with_status(reply_refused, warp::http::StatusCode::UNAUTHORIZED);

            if let Some(user) = yaml_config.users().get(&body.id) {
                let r = bcrypt::verify(body.password.clone(), user.hash_password());
                if !r.unwrap_or(false) {
                    return refused;
                }

                let exp = Timestamp::now().checked_add(24.hour()).unwrap().as_second();
                let session = SessionJwt {
                    id: body.id.clone(),
                    avatar: user.avatar().clone(),
                    display_name: user.display_name().clone(),
                    is_admin: *user.is_admin(),
                    exp,
                };
                let jwt = jsonwebtoken::encode(
                    &jsonwebtoken::Header::default(),
                    &session,
                    &EncodingKey::from_secret(config.hash_salt().as_ref()).unwrap(),
                )
                .unwrap();
                let reply = warp::reply::json(&json!({"status": 200, "data": {"jwt": jwt}}));
                warp::reply::with_status(reply, warp::http::StatusCode::OK)
            } else {
                refused
            }
        })
}
