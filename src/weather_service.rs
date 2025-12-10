use serde::Deserialize;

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

pub async fn fetch_weather(lat: f64, lon: f64) -> Result<CurrentWeather, reqwest::Error> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current_weather=true",
        lat, lon
    );
    let resp = reqwest::get(&url).await?.json::<WeatherResponse>().await?;
    Ok(resp.current_weather)
}
