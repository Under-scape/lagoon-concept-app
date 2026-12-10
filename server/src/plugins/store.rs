use std::{fs, sync::{Arc, atomic::AtomicBool}};

use mlua::{Table, UserData};

use crate::utils::logger::{log_error, log_info};



#[derive(Debug)]
pub struct Store {
    loaded: Arc<AtomicBool>
}

impl Store {
    pub fn new() -> Self {
        Self {
            loaded: Arc::new(AtomicBool::new(false))
        }
    }

    pub fn load(&mut self) {
        let mut loaded = false;
        if let Ok(true) = fs::exists("plugins/.data") {
            loaded = true;
            log_info("Storage folder for plugins found.");
        } else if let Ok(_) = fs::create_dir_all("plugins/.data") {
            log_info("Create a storage folder for the plugins!");
            loaded = true;
        } else {
            log_error("Unable to read or create the storage folder for the plugins. (plugins/.data)");
        }
 
        self.loaded.store(loaded, std::sync::atomic::Ordering::Relaxed);
    } 

    pub fn save(&self, key: String, value: Table) {
        
    }
}

impl UserData for Store {

}