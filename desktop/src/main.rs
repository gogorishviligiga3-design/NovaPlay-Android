use eframe::egui;

struct NovaPlayApp {
    connected: bool,
}

impl Default for NovaPlayApp {
    fn default() -> Self {
        Self { connected: false }
    }
}

impl eframe::App for NovaPlayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(12, 12, 12)))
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
                ui.label("Keyboard • Mouse • Gamepad");
            });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "NovaPlay",
        options,
        Box::new(|_cc| Ok(Box::new(NovaPlayApp::default()))),
    )
}
