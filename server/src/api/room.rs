use serde::Serialize;
use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::{
    api::users::me::decode_jwt, mediasoup::manager::MediaSoupManager, utils::config::Config,
    ws::states::ClientState,
};

#[derive(Serialize, Debug)]
struct Room {
    clients: Vec<ClientState>,
    name: String,
    max_connected: usize,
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
                                clients.push(ClientState::from_client(&client).await);
                            }

                            let reply = warp::reply::json(
                                &json!({"status": 200, "data": Room { clients, name: router.name().clone(), max_connected: *router.max_connected() }}),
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
