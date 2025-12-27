use chrono::{DateTime, Utc};
use chrono_tz::Pacific::Auckland;

pub fn format_time_date(time_str: &str) -> String {
    let dt_utc: DateTime<Utc> =
        time_str.parse().unwrap_or_else(|_| Utc::now());

    let dt_nz = dt_utc.with_timezone(&Auckland);

    dt_nz.format("%Y-%m-%d").to_string()
}

pub fn format_time_hour(time_str: &str) -> String {
    let dt_utc: DateTime<Utc> =
        time_str.parse().unwrap_or_else(|_| Utc::now());

    let dt_nz = dt_utc.with_timezone(&Auckland);

    dt_nz.format("%H:%M").to_string()
}

pub fn format_temperature(temp: f64) -> String {
    format!("{:.1}°C", temp)
}