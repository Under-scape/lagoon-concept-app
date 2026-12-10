use serde::Serialize;
use serde_json::json;
use warp::{Filter, reject::Rejection, reply::Reply};

use crate::{
    api::users::me::decode_jwt, mediasoup::manager::MediaSoupManager,
    plugins::manager::PluginManager, utils::config::Config, ws::states::ClientState,
};

/// Public plugin info sent to the frontend.
#[derive(Serialize, Debug)]
struct Plugin {
    name: String,
    version: String,
    author: String,
    description: Option<String>,
    /// File name in the plugin's `static/` folder; the frontend imports it from `/plugins/<name>/<client_script>`.
    client_script: Option<String>,
}

#[derive(Serialize, Debug)]
struct Room {
    clients: Vec<ClientState>,
    name: String,
    max_connected: usize,
    plugins: Vec<Plugin>,
}

pub fn route(
    config: Config,
    mediasoup_manager: MediaSoupManager,
    pm: PluginManager,
) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::get()
        .and(warp::path!("room"))
        .and(warp::header::optional("X-JWT"))
        .and(warp::path::end())
        .then(move |x_jwt: Option<String>| {
            let config = config.clone();
            let pm = pm.clone();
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

                            let mut plugins = Vec::new();
                            for p in pm.plugins.values() {
                                plugins.push(Plugin {
                                    name: p.name().clone(),
                                    author: p.author().clone(),
                                    description: p.description().clone(),
                                    version: p.version().clone(),
                                    client_script: p.client_script().clone(),
                                });
                            }
                            
                            let reply = warp::reply::json(
                                &json!({"status": 200, "data": Room { clients, name: router.name().clone(), max_connected: *router.max_connected(), plugins }}),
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
