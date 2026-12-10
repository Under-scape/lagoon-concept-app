use std::{collections::HashMap, fs, process};

use dotenvy::var;
use getset::Getters;
use serde::{Deserialize, Serialize};

use crate::utils::logger::{log_error, log_info};

#[derive(Debug, Deserialize, Serialize, Clone, Getters)]
#[getset(get = "pub")]
pub struct UserConfig {
    display_name: String,
    hash_password: String,
    avatar: String,
    is_admin: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone, Getters)]
#[getset(get = "pub")]
pub struct YamlConfig {
    users: HashMap<String, UserConfig>,
}

#[derive(Getters, Debug, Clone)]
#[getset(get = "pub")]
pub struct Config {
    server_public_ip: String,
    api_port: u16,
    hash_salt: String,
    webrtc_server_port: u16,
    channel_name: String,
    protocol_mode: String,
    max_connected: usize,
    enable_invite_account: bool,

    yaml_config: YamlConfig,
}

impl Config {
    pub fn new() -> Self {
        let server_public_ip = var("SERVER_PUBLIC_IP").unwrap_or(String::new());
        if server_public_ip.len() == 0 {
            log_error("Your server's public IP address must be configured.");
            process::exit(1);
        }

        let api_port = var("API_PORT").unwrap_or(String::from("3030"));
        let api_port: u16 = api_port.parse().unwrap_or(3030);

        let enable_invite_account = match var("ENABLE_INVITE_ACCOUNT") {
            Ok(v) => v == "true".to_string(),
            Err(_) => false
        };

        let max_connected = var("MAX_CONNECTED").unwrap_or(String::from("5"));
        let max_connected: usize = max_connected.parse().unwrap_or(5);

        let webrtc_server_port = var("WEBRTC_PORT").unwrap_or(String::from("4000"));
        let webrtc_server_port: u16 = webrtc_server_port.parse().unwrap_or(4000);

        let channel_name = var("CHANNEL_NAME").unwrap_or("Lagoon Channel".to_string());
        let protocol_mode = var("PROTOCOL_MODE").unwrap_or("udp".to_string());

        let hash_salt = var("HASH_SALT").unwrap_or(String::new());
        if hash_salt.len() < 32 {
            log_error("Your HASH_SALT must be at least 32 characters long!");
            process::exit(1);
        }

        let yaml_config_string = match fs::read_to_string("config.yaml") {
            Ok(v) => v,
            Err(_) => {
                log_error("Unable to read the config.yaml file.");
                process::exit(1);
            }
        };
        let yaml_config: YamlConfig = match serde_yaml::from_str(&yaml_config_string) {
            Ok(v) => v,
            Err(_) => {
                log_error("Unable to read the content of config.yaml file.");
                process::exit(1);
            }
        };
        
        log_info("Configuration loaded !");

        Self {
            server_public_ip,
            api_port,
            hash_salt,
            webrtc_server_port,
            channel_name,
            protocol_mode,
            max_connected,
            enable_invite_account,

            yaml_config,
        }
    }
}
