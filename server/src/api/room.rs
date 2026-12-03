use std::sync::atomic::Ordering;

use serde::Serialize;
use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::{
    api::users::me::decode_jwt, mediasoup::manager::MediaSoupManager, utils::config::Config,
    ws::enums::ClientState,
};

#[derive(Serialize, Debug)]
struct Room {
    clients: Vec<ClientState>,
}

pub fn route(
    config: Config,
    mediasoup_manager: MediaSoupManager,
) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::get()
        .and(warp::path!("room"))
        .and(warp::header::optional("X-JWT"))
        .and(warp::path::end())
        .then(move |x_jwt: Option<String>| {
            let config = config.clone();
            let mediasoup_manager = mediasoup_manager.clone();
            async move {
                match x_jwt {
                    Some(jwt) => {
                        if let Some(_session) = decode_jwt(config.clone(), jwt) {
                            let router: crate::mediasoup::router::LagoonRouter =
                                mediasoup_manager.router().read().await.clone();
                            let mut clients: Vec<ClientState> = vec![];
                            for client in router.clients().read().await.values() {
                                let session = client.session().clone().unwrap();
                                clients.push(ClientState {
                                    display_name: session.display_name().clone(),
                                    avatar: session.avatar().clone(),
                                    is_admin: *session.is_admin(),
                                    producer_id: client.producer_id().read().await.clone(),
                                    deafened: client.is_deafened().load(Ordering::Relaxed),
                                    muted: client.is_muted().load(Ordering::Relaxed),
                                    is_force_deafened: client
                                        .is_force_deafened()
                                        .load(Ordering::Relaxed),
                                    is_force_muted: client.is_force_muted().load(Ordering::Relaxed),
                                    uuid: client.uuid().clone(),
                                });
                            }

                            let reply = warp::reply::json(
                                &json!({"status": 200, "data": Room { clients }}),
                            );
                            warp::reply::with_status(reply, warp::http::StatusCode::OK)
                        } else {
                            let reply = warp::reply::json(
                                &json!({"status": 401, "message": "Jwt Invalid."}),
                            );
                            warp::reply::with_status(reply, warp::http::StatusCode::UNAUTHORIZED)
                        }
                    }
                    None => {
                        let reply = warp::reply::json(
                            &json!({"status": 400, "message": "You must provide a JWT."}),
                        );
                        warp::reply::with_status(reply, warp::http::StatusCode::BAD_REQUEST)
                    }
                }
            }
        })
}
