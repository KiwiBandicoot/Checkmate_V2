mod weather_service;
mod weather_utils;
mod weather_codes;

use eframe::egui;
use weather_service::{fetch_weather_for_location, CurrentWeather};
use weather_utils::{format_temperature, format_time_date, format_time_hour};
use weather_codes::weather_icon_filename;
use image::GenericImageView;
use tokio;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

struct WeatherApp {
    weather: Option<CurrentWeather>,
    location_query: String,
    location_name: Option<String>,
    loading: bool,
    error: Option<String>,
    receiver: Option<Receiver<Result<(String, CurrentWeather), String>>>,
}

impl Default for WeatherApp {
    fn default() -> Self {
        Self {
            weather: None,
            location_query: "Auckland".to_string(),
            location_name: None,
            loading: true,
            error: None,
            receiver: None,
        }
    }
}

impl eframe::App for WeatherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.loading && self.receiver.is_none() {
            let ctx_clone = ctx.clone();
            let (sender, receiver) = channel();
            self.receiver = Some(receiver);
            let location_query = self.location_query.clone();

            tokio::spawn(async move {
                let result = fetch_weather_for_location(&location_query).await;
                let _ = sender.send(result);
                ctx_clone.request_repaint();
            });
        }

        if let Some(receiver) = &self.receiver {
            if let Ok(result) = receiver.try_recv() {
                match result {
                    Ok((location_name, weather)) => {
                        self.weather = Some(weather);
                        self.location_name = Some(location_name);
                        self.loading = false;
                    }
                    Err(err) => {
                        self.error = Some(err);
                        self.loading = false;
                    }
                }
                self.receiver = None;
            }
        }

        let mut search_requested = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("CheckMate")
                        .size(16.0)
                        .strong()
                        .color(egui::Color32::LIGHT_BLUE),
                );
                ui.add_space(6.0);

                ui.add_enabled_ui(!self.loading, |ui| {
                    ui.horizontal(|ui| {
                        let response = ui.add_sized(
                            [120.0, 24.0],
                            egui::TextEdit::singleline(&mut self.location_query),
                        );
                        if response.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter))
                        {
                            search_requested = true;
                        }
                        if ui.button("Search").clicked() {
                            search_requested = true;
                        }
                    });
                });

                if let Some(weather) = &self.weather {
                    let location_name = self.location_name.as_deref().unwrap_or("Weather");
                    ui.label(
                        egui::RichText::new(format!("{} Weather", location_name))
                            .size(14.0)
                            .strong()
                    );
                    ui.add_space(5.0);
        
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
                            ui.add(egui::Image::new(&texture).max_size(egui::vec2(40.0, 40.0)));
                        }
                    }
                    ui.label(
                        egui::RichText::new(format_temperature(weather.temperature))
                            .size(20.0)
                    );

                    ui.label(
                        egui::RichText::new(format_time_date(&weather.time))
                            .size(12.0)
                    );
                    ui.label(
                        egui::RichText::new(format_time_hour(&weather.time))
                            .size(12.0)
                    );
                } else {
                    ui.label("Checking weather...");
                    ui.add_space(6.0);
                }
                if let Some(error) = &self.error {
                    ui.label(format!("Error: {}", error));
                }
                if self.loading {
                    ui.add(egui::Spinner::new().size(16.0));
                    ctx.request_repaint_after(Duration::from_millis(16));
                }
            });
        });

        if search_requested {
            self.loading = true;
            self.error = None;
        }
    }
}
#[tokio::main]
async fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([200.0, 240.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Checkmate",
        options,
        Box::new(|_cc| Box::new(WeatherApp::default())),
    )
}
