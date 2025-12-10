pub fn weather_icon_filename(code: u8) -> &'static str {
    match code {
        0 => "assets/clear.png",
        1..=3 => "assets/partly_cloudy.png",
        45 | 48 => "assets/fog.png",
        51..=55 => "assets/rain.png",
        61..=65 => "assets/rain.png",
        71..=75 => "assets/snow.png",
        80..=82 => "assets/rain.png",
        95 => "assets/thunderstorm.png",
        _ => "assets/unknown.png",
    }
}
