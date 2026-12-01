use std::process;

use dotenvy::var;
use getset::Getters;

use crate::utils::logger::{log_error, log_info};

#[derive(Getters, Debug, Clone)]
#[getset(get = "pub")]
pub struct Config {
    server_public_ip: String,
}

impl Config {
    pub fn new() -> Self {

        let server_public_ip = var("SERVER_PUBLIC_IP").unwrap_or(String::new());
        if server_public_ip.len() == 0 {
            log_error("Your server's public IP address must be configured.");
            process::exit(1);
        }

        log_info("Configuration loaded !");

        Self {
            server_public_ip
        }
    }
}