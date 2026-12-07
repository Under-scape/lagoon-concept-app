use warp::{Filter, filters::ws::Ws, reject::Rejection, reply::Reply};

use crate::{mediasoup::manager::MediaSoupManager, utils::config::Config, ws::client::Client};

pub mod client;
pub mod states;
pub mod body;

pub fn route(
    config: Config,
    mediasoup_manager: MediaSoupManager,
) -> impl Filter<Extract = (impl Reply,), Error = Rejection> + Clone {
    warp::ws()
        .and(warp::path("ws"))
        .and(warp::path::end())
        .then(move |client: Ws| {
            let config = config.clone();
            let mediasoup_manager = mediasoup_manager.clone();
            async move {
                let new_client = Client::new(config, mediasoup_manager).await;
                client.on_upgrade(async move |ws| new_client.handle_client(ws).await)
            }
        })
}
