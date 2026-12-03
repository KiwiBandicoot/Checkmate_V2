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

#[derive(Debug, Deserialize)]
struct GeocodingResponse {
    results: Option<Vec<GeocodedLocation>>,
}

#[derive(Debug, Deserialize)]
struct GeocodedLocation {
    name: String,
    country: Option<String>,
    latitude: f64,
    longitude: f64,
}

pub async fn fetch_weather_for_location(
    query: &str,
) -> Result<(String, CurrentWeather), String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("Enter a city or place name.".to_string());
    }

    dotenvy::dotenv().map_err(|err| format!("Failed to load .env: {}", err))?;
    let geocoding_api_url = env::var("GEOCODING_API_URL")
        .map_err(|_| "GEOCODING_API_URL is not set in .env.".to_string())?;
    let weather_api_url = env::var("WEATHER_API_URL")
        .map_err(|_| "WEATHER_API_URL is not set in .env.".to_string())?;
    let client = reqwest::Client::new();

    let geocoding = client
        .get(geocoding_api_url)
        .query(&[("name", query), ("count", "1"), ("language", "en"), ("format", "json")])
        .send()
        .await
        .map_err(|err| err.to_string())?
        .error_for_status()
        .map_err(|err| err.to_string())?
        .json::<GeocodingResponse>()
        .await
        .map_err(|err| err.to_string())?;

    let location = geocoding
        .results
        .and_then(|mut results| if results.is_empty() { None } else { Some(results.remove(0)) })
        .ok_or_else(|| format!("No location found for \"{}\".", query))?;
    let location_name = match location.country {
        Some(country) => format!("{}, {}", location.name, country),
        None => location.name,
    };

    let weather = client
        .get(weather_api_url)
        .query(&[
            ("latitude", location.latitude.to_string()),
            ("longitude", location.longitude.to_string()),
            ("current_weather", "true".to_string()),
            ("timezone", "auto".to_string()),
        ])
        .send()
        .await
        .map_err(|err| err.to_string())?
        .error_for_status()
        .map_err(|err| err.to_string())?
        .json::<WeatherResponse>()
        .await
        .map_err(|err| err.to_string())?;

    Ok((location_name, weather.current_weather))
}
