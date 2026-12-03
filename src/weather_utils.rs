use chrono::NaiveDateTime;

fn parse_local_time(time_str: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(time_str, "%Y-%m-%dT%H:%M").ok()
}

pub fn format_time_date(time_str: &str) -> String {
    parse_local_time(time_str)
        .map(|time| time.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "Date unavailable".to_string())
}

pub fn format_time_hour(time_str: &str) -> String {
    parse_local_time(time_str)
        .map(|time| time.format("%H:%M").to_string())
        .unwrap_or_else(|| "Time unavailable".to_string())
}

pub fn format_temperature(temp: f64) -> String {
    return format!("{:.1}°C", temp);
}