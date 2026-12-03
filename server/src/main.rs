use crate::app::App;

pub mod api;
pub mod app;
pub mod utils;
pub mod ws;

#[tokio::main]
async fn main() {
    let app = App::new();
    app.run().await;
}
