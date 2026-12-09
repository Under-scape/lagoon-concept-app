use crate::app::App;

pub mod api;
pub mod app;
pub mod mediasoup;
pub mod plugins;
pub mod utils;
pub mod ws;

#[tokio::main]
async fn main() {
    let app = App::new().await;
    app.run().await;
}
