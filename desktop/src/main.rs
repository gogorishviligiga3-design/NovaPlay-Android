use eframe::egui;

struct NovaPlayApp {
    connected: bool,
    last_key: String,
}

impl Default for NovaPlayApp {
    fn default() -> Self {
        Self {
            connected: false,
            last_key: "None".to_string(),
        }
    }
}

impl eframe::App for NovaPlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.input(|input| {
            for event in &input.events {
                if let egui::Event::Key { key, pressed: true, .. } = event {
                    self.last_key = format!("{:?}", key);
                }
            }
        });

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

                if self.connected {
                    ui.colored_label(
                        egui::Color32::GREEN,
                        "Connection interface ready",
                    );
                }

                ui.separator();
                ui.heading("Computer Controls");

                ui.label("Keyboard: WASD, arrows, Enter, Escape");
                ui.label(format!("Last key pressed: {}", self.last_key));

                ui.label("Mouse: supported by desktop interface");
                ui.label("Gamepad: integration coming next");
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
