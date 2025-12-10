mod weather_service;
mod weather_utils;
mod weather_codes;

use eframe::egui;
use weather_service::{fetch_weather, CurrentWeather};
use weather_utils::{format_temperature, format_time};
use weather_codes::weather_icon_filename;
use image::GenericImageView;
use tokio;
use std::sync::mpsc::{channel, Receiver};
struct WeatherApp {
    weather: Option<CurrentWeather>,
    loading: bool,
    error: Option<String>,
    receiver: Option<Receiver<Result<CurrentWeather, String>>>,
}
impl Default for WeatherApp {
    fn default() -> Self {
        Self {
            weather: None,
            loading: true,
            error: None,
            receiver: None,
        }
    }
}
impl eframe::App for WeatherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.loading && self.weather.is_none() && self.error.is_none() {
            let ctx_clone = ctx.clone();
            let (sender, receiver) = channel();
            self.receiver = Some(receiver);
            self.loading = false;

            tokio::spawn(async move {
                let result = match fetch_weather(-36.8485, 174.7633).await {
                    Ok(weather) => Ok(weather),
                    Err(err) => Err(err.to_string()),
                };
                let _ = sender.send(result);
                ctx_clone.request_repaint();
            });
        }

        // Check for results from the async task
        if let Some(receiver) = &self.receiver {
            if let Ok(result) = receiver.try_recv() {
                match result {
                    Ok(weather) => {
                        self.weather = Some(weather);
                    }
                    Err(err) => {
                        self.error = Some(err);
                    }
                }
                self.receiver = None;
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                if let Some(weather) = &self.weather {
                    // City label
                    ui.label(
                        egui::RichText::new("Auckland Weather")
                            .size(14.0)
                            .strong()
                    );
                    ui.add_space(5.0);
        
                    // Load PNG icon
                    let icon_path = weather_icon_filename(weather.weathercode);
                    if let Ok(bytes) = std::fs::read(icon_path) {
                        if let Ok(image) = image::load_from_memory(&bytes) {
                            let size = image.dimensions();
                            let image = image.to_rgba8();
                            let pixels = image.as_flat_samples();
                            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                                [size.0 as usize, size.1 as usize],
                                pixels.as_slice(),
                            );
                            let texture: egui::TextureHandle = ctx.load_texture(
                                "weather_icon",
                                color_image,
                                Default::default(),
                            );
                            ui.add(egui::Image::new(&texture).max_size(egui::vec2(32.0, 32.0))); // adjust size
                        }
                    }
                    ui.label(
                        egui::RichText::new(format_temperature(weather.temperature))
                            .size(20.0)
                    );

                    // Weather description
                    ui.label(
                        egui::RichText::new(format!("Weather code: {}", weather.weathercode))
                            .size(14.0)
                    );

                    // Time
                    ui.label(
                        egui::RichText::new(format_time(&weather.time))
                            .size(12.0)
                    );
                } else if let Some(error) = &self.error {
                    ui.label(format!("Error: {}", error));
                } else {
                    ui.label("Loading weather...");
                }
            });
        });
    }
}
#[tokio::main]
async fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([200.0, 200.0])
            .with_resizable(false),
        ..Default::default() // no app_icon to avoid Windows winapi errors
    };

    eframe::run_native(
        "Weather App",
        options,
        Box::new(|_cc| Box::new(WeatherApp::default())),
    )
}
