use chrono::{DateTime, Utc};

pub fn format_time(time_str: &str) -> String {
    let dt: DateTime<Utc> = time_str.parse().unwrap_or_else(|_| Utc::now());
    dt.format("%Y-%m-%d %H:%M").to_string()
}

pub fn format_temperature(temp: f64) -> String {
    format!("{:.1}°C", temp)
}
