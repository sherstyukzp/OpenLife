use chrono::{SecondsFormat, Utc};
use uuid::Uuid;

pub fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn today_utc() -> String {
    Utc::now().date_naive().to_string()
}

pub fn day_from_rfc3339(value: &str) -> String {
    value.chars().take(10).collect()
}
