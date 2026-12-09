use warp::{Filter, filters::ws::Ws, reject::Rejection, reply::Reply};

use crate::{
    mediasoup::manager::MediaSoupManager, plugins::manager::PluginManager, utils::config::Config,
    ws::client::Client,
};

pub mod body;
pub mod client;
pub mod states;

pub fn route(
    config: Config,
    mediasoup_manager: MediaSoupManager,
    pm: PluginManager,
) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::ws()
        .and(warp::path("ws"))
        .and(warp::path::end())
        .then(move |client: Ws| {
            let config = config.clone();
            let mediasoup_manager = mediasoup_manager.clone();
            let pm = pm.clone();
            async move {
                let new_client = Client::new(config, mediasoup_manager, pm).await;
                client.on_upgrade(async move |ws| new_client.handle_client(ws).await)
            }
        })
}
