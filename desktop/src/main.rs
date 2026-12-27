use eframe::egui;
use gilrs::{EventType, Gilrs};

struct NovaPlayApp {
    connected: bool,
    last_key: String,
    gilrs: Option<Gilrs>,
    gamepad_status: String,
}

impl Default for NovaPlayApp {
    fn default() -> Self {
        Self {
            connected: false,
            last_key: "None".to_string(),
            gilrs: Gilrs::new().ok(),
            gamepad_status: "Waiting for controller".to_string(),
        }
    }
}

impl eframe::App for NovaPlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.input(|input| {
            for event in &input.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    ..
                } = event {
                    self.last_key = format!("{:?}", key);
                }
            }
        });

        if let Some(gilrs) = &mut self.gilrs {
            let mut status = None;

            while let Some(event) = gilrs.next_event() {
                status = Some(match event.event {
                    EventType::Connected => "Controller connected".to_string(),
                    EventType::Disconnected => "Controller disconnected".to_string(),
                    EventType::ButtonPressed(button, _) =>
                        format!("Button pressed: {:?}", button),
                    EventType::ButtonReleased(button, _) =>
                        format!("Button released: {:?}", button),
                    EventType::AxisChanged(axis, value, _) =>
                        format!("{:?}: {:.2}", axis, value),
                    _ => "Controller event detected".to_string(),
                });
            }

            if let Some(status) = status {
                self.gamepad_status = status;
            }
        } else {
            self.gamepad_status = "Gamepad initialization unavailable".to_string();
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(
                egui::Color32::from_rgb(12, 12, 12),
            ))
            .show(ctx, |ui| {
                ui.heading(
                    egui::RichText::new("NOVAPLAY")
                        .size(36.0)
                        .color(egui::Color32::from_rgb(255, 120, 20)),
                );

                ui.label("PlayStation Remote Streaming");
                ui.separator();

                if ui.button("Connect to PS5").clicked() {
                    self.connected = true;
                }

                ui.heading("Computer Controls");
                ui.label(format!("Last key: {}", self.last_key));
                ui.label(format!("Gamepad: {}", self.gamepad_status));
                ui.label("Mouse: UI interaction enabled");
            });

        ctx.request_repaint();
    }
}

fn main() -> Result<(), eframe::Error> {
    eframe::run_native(
        "NovaPlay",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(NovaPlayApp::default()))),
    )
}
