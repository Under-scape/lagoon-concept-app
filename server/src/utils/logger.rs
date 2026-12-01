use colorama::Colored;
use jiff::ZonedDateTime;

pub fn get_now() -> String {
    let now = ZonedDateTime::now();

    return format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        now.year(),
        now.day(),
        now.month(),
        now.hour(),
        now.minute(),
        now.second()
    );
}

pub fn log_error(message: &str) {
    let mut log = format!("[{}] [ERROR] {}", get_now(), message);
    log.color("red");
    println!("{log}");
}

pub fn log_info(message: &str) {
    let mut log: String = format!("[{}] [INFO] {}", get_now(), message);
    log.color("green");
    println!("{log}");
}
