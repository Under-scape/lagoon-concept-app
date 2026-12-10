use getset::Getters;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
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
    is_invite: Option<bool>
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

type HmacSha256 = Hmac<Sha256>;

fn public_id(server_key: &[u8], login: &str, password: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(server_key).expect("clé valide");
    mac.update(login.as_bytes());
    mac.update(b"\0");
    mac.update(password.as_bytes());
    let tag = mac.finalize().into_bytes();
    tag[..16].iter().map(|b| format!("{:02x}", b)).collect()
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
            } else if *config.enable_invite_account() && body.is_invite.unwrap_or(false) {

                let exp = Timestamp::now().checked_add(24.hour()).unwrap().as_second();
                let session = SessionJwt {
                    id: public_id(&config.hash_salt().clone().into_bytes(), &body.id, &body.password),
                    avatar: "/assets/default_profile_picture.png".to_string(),
                    display_name: body.id,
                    is_admin: false,
                    exp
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
