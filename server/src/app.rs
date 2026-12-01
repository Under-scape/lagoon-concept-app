use dotenvy::dotenv;

use crate::utils::config::Config;



pub struct App {

}

impl App {
    pub fn new() -> Self {

        let _ = dotenv();
        let config = Config::new();

        dbg!(config);

        Self {}
    }
}