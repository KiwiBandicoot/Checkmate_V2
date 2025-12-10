use chrono::{DateTime, Utc};

pub fn format_time_date(time_str: &str) -> String {
    let dt: DateTime<Utc> = time_str.parse().unwrap_or_else(|_| Utc::now());
    dt.format("%Y-%m-%d").to_string()
}

pub fn format_time_hour(time_str: &str) -> String {
    let dt: DateTime<Utc> = time_str.parse().unwrap_or_else(|_| Utc::now());
    dt.format("%H:%M").to_string()
}

pub fn format_temperature(temp: f64) -> String {
    format!("{:.1}°C", temp)
}
