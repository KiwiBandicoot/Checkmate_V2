use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct CurrentWeather {
    pub temperature: f64,
    pub weathercode: u8,
    pub time: String,
}

#[derive(Debug, Deserialize)]
struct WeatherResponse {
    pub current_weather: CurrentWeather,
}

pub async fn fetch_weather(lat: f64, lon: f64) -> Result<CurrentWeather, String> {
    dotenvy::dotenv().map_err(|err| err.to_string())?;
    let url = env::var("WEATHER_API_URL").map_err(|err| err.to_string())?;
    let resp = reqwest::Client::new()
        .get(url)
        .query(&[
            ("latitude", lat.to_string()),
            ("longitude", lon.to_string()),
            ("current_weather", "true".to_string()),
        ])
        .send()
        .await
        .map_err(|err| err.to_string())?
        .error_for_status()
        .map_err(|err| err.to_string())?
        .json::<WeatherResponse>()
        .await
        .map_err(|err| err.to_string())?;
    Ok(resp.current_weather)
}
