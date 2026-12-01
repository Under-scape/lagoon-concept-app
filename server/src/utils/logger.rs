use std::time::SystemTime;

use jiff::ZonedDateTime;

pub fn log_error(message: &str) {
    let now = ZonedDateTime::now();
    println!("[{now}] [ERROR] {message}");
}