use std::process;

use dotenvy::var;
use getset::Getters;

use crate::utils::logger::{log_error, log_info};

#[derive(Getters, Debug, Clone)]
#[getset(get = "pub")]
pub struct Config {
    server_public_ip: String,
    api_port: usize,
    hash_salt: String,
}

impl Config {
    pub fn new() -> Self {
        let server_public_ip = var("SERVER_PUBLIC_IP").unwrap_or(String::new());
        if server_public_ip.len() == 0 {
            log_error("Your server's public IP address must be configured.");
            process::exit(1);
        }

        let api_port = var("API_PORT").unwrap_or(String::from("3030"));
        let api_port: usize = api_port.parse().unwrap_or(3030);

        let hash_salt = var("HASH_SALT").unwrap_or(String::new());
        if hash_salt.len() < 32 {
            log_error("Your HASH_SALT must be at least 32 characters long!");
            process::exit(1);
        }

        log_info("Configuration loaded !");

        Self {
            server_public_ip,
            api_port,
            hash_salt,
        }
    }
}
