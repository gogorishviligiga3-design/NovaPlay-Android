mod gameplay_window;

use eframe::egui;
use gilrs::{EventType, Gilrs};
use rp_core::ControllerState;
use rp_proto::controller::{
    BUTTON_CROSS,
    BUTTON_MOON,
    BUTTON_BOX,
    BUTTON_PYRAMID,
    BUTTON_DPAD_LEFT,
    BUTTON_DPAD_RIGHT,
    BUTTON_DPAD_UP,
    BUTTON_DPAD_DOWN,
    BUTTON_L1,
    BUTTON_R1,
    BUTTON_L3,
    BUTTON_R3,
    BUTTON_OPTIONS,
    BUTTON_SHARE,
    BUTTON_PS,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
const BG: egui::Color32 = egui::Color32::from_rgb(9, 13, 23);
const PANEL: egui::Color32 = egui::Color32::from_rgb(18, 25, 39);
const PANEL_LIGHT: egui::Color32 = egui::Color32::from_rgb(29, 39, 57);
const ORANGE: egui::Color32 = egui::Color32::from_rgb(255, 125, 30);
const WHITE: egui::Color32 = egui::Color32::WHITE;
const MUTED: egui::Color32 = egui::Color32::from_rgb(145, 157, 178);

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Home,
    Consoles,
    Controller,
    Settings,
}

struct NovaPlayApp {
    controller_state: ControllerState,
    page: Page,
    console_name: String,
    connection_status: String,
    last_key: String,
    gamepad_status: String,
    gilrs: Option<Gilrs>,
    vibration: bool,
    show_fps: bool,
    native_hwnd: Option<isize>,
    gameplay_hwnd: Option<isize>,
}

impl Default for NovaPlayApp {
    fn default() -> Self {
        Self {
            controller_state: ControllerState::default(),
            page: Page::Home,
            console_name: "PS5-054".into(),
            connection_status: "Offline".into(),
            last_key: "None".into(),
            gamepad_status: "Waiting for controller".into(),
            gilrs: Gilrs::new().ok(),
            vibration: true,
            show_fps: true,
            native_hwnd: None,
            gameplay_hwnd: None,
        }
    }
}

impl NovaPlayApp {
    fn card<R>(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::new()
            .fill(PANEL)
            .corner_radius(16)
            .inner_margin(20)
            .show(ui, content)
            .inner
    }

    fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(
            egui::RichText::new(title)
                .size(29.0)
                .strong()
                .color(WHITE),
        );
        ui.label(
            egui::RichText::new(subtitle)
                .size(13.0)
                .color(MUTED),
        );
        ui.add_space(20.0);
    }

    fn orange_button(ui: &mut egui::Ui, label: &str) -> bool {
        ui.add_sized(
            [220.0, 48.0],
            egui::Button::new(
                egui::RichText::new(label)
                    .strong()
                    .size(16.0)
                    .color(egui::Color32::BLACK),
            )
            .fill(ORANGE)
            .corner_radius(12),
        )
        .clicked()
    }

    fn navigation(&mut self, ui: &mut egui::Ui, page: Page, label: &str) {
        let selected = self.page == page;
        let color = if selected { ORANGE } else { MUTED };

        let button = egui::Button::new(
            egui::RichText::new(label)
                .size(15.0)
                .color(color),
        )
        .fill(if selected { PANEL_LIGHT } else { BG })
        .corner_radius(10);

        if ui.add_sized([ui.available_width(), 44.0], button).clicked() {
            self.page = page;
        }
    }

    fn home(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Home", "Your PlayStation remote play dashboard");

        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.colored_label(
                    egui::Color32::from_rgb(240, 75, 75),
                    "●",
                );
                ui.label(
                    egui::RichText::new(&self.connection_status)
                        .color(MUTED),
                );
            });

            ui.add_space(14.0);

            ui.label(
                egui::RichText::new(&self.console_name)
                    .size(38.0)
                    .strong()
                    .color(WHITE),
            );

            ui.label(
                egui::RichText::new("PlayStation 5")
                    .size(15.0)
                    .color(MUTED),
            );

            ui.add_space(22.0);
            ui.separator();
            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("LAST PLAYED")
                    .size(11.0)
                    .color(MUTED),
            );
            ui.label(
                egui::RichText::new("Not available")
                    .color(WHITE),
            );

            ui.add_space(20.0);

            if Self::orange_button(ui, "▶   Try to Connect") {
    match gameplay_window::create() {
        Ok(hwnd) => {
            self.gameplay_hwnd = Some(hwnd.0 as isize);
            self.connection_status =
                "Gameplay window opened".into();
        }
        Err(error) => {
            self.connection_status =
                format!("Window error: {}", error);
        }
    }
            }

            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(
                    "Remote connection is still under development.",
                )
                .size(11.0)
                .color(MUTED),
            );
        });

        ui.add_space(18.0);

        ui.columns(2, |columns| {
            Self::card(&mut columns[0], |ui| {
                ui.label(
                    egui::RichText::new("CONTROLLER")
                        .size(11.0)
                        .color(MUTED),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Gamepad")
                        .size(20.0)
                        .strong()
                        .color(WHITE),
                );
                ui.label(
                    egui::RichText::new(&self.gamepad_status)
                        .size(12.0)
                        .color(MUTED),
                );
            });

            Self::card(&mut columns[1], |ui| {
                ui.label(
                    egui::RichText::new("KEYBOARD")
                        .size(11.0)
                        .color(MUTED),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(&self.last_key)
                        .size(20.0)
                        .strong()
                        .color(WHITE),
                );
                ui.label(
                    egui::RichText::new("Last key pressed")
                        .size(12.0)
                        .color(MUTED),
                );
            });
        });
    }

    fn consoles(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Consoles", "Manage your PlayStation devices");

        Self::card(ui, |ui| {
            ui.label(
                egui::RichText::new(&self.console_name)
                    .size(27.0)
                    .strong()
                    .color(WHITE),
            );
            ui.label(
                egui::RichText::new("PlayStation 5")
                    .color(MUTED),
            );

            ui.add_space(12.0);
            ui.label("Status: Offline");
            ui.add_space(15.0);

            if ui.button("Rename console").clicked() {
                self.console_name = "My PlayStation 5".into();
            }

            if ui.button("Reset name").clicked() {
                self.console_name = "PS5-054".into();
            }

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(
                    "Pairing and device registration are not implemented yet.",
                )
                .size(12.0)
                .color(MUTED),
            );
        });

        ui.add_space(16.0);

        if Self::orange_button(ui, "+   Add console") {
            self.connection_status =
                "Console registration is not implemented yet".into();
        }
    }

    fn controller(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Controller", "Keyboard and gamepad information");

        Self::card(ui, |ui| {
            ui.label(
                egui::RichText::new("GAMEPAD")
                    .size(12.0)
                    .strong()
                    .color(ORANGE),
            );

            ui.add_space(12.0);

            ui.label(
                egui::RichText::new(&self.gamepad_status)
                    .size(18.0)
                    .color(WHITE),
            );

            ui.add_space(18.0);
            ui.separator();
            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("KEYBOARD")
                    .size(12.0)
                    .strong()
                    .color(ORANGE),
            );

            ui.label(
                egui::RichText::new(format!("Last key: {}", self.last_key))
                    .size(16.0)
                    .color(WHITE),
            );

            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(
                    "Input detection is available. Remote input forwarding is not implemented.",
                )
                .size(12.0)
                .color(MUTED),
            );
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        Self::heading(ui, "Settings", "Customize your NovaPlay experience");

        Self::card(ui, |ui| {
            ui.label(
                egui::RichText::new("GENERAL")
                    .size(12.0)
                    .strong()
                    .color(ORANGE),
            );

            ui.add_space(12.0);

            ui.checkbox(&mut self.show_fps, "Show FPS");
            ui.checkbox(&mut self.vibration, "Controller vibration preference");

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("APPEARANCE")
                    .size(12.0)
                    .strong()
                    .color(ORANGE),
            );

            ui.label(
                egui::RichText::new("NovaPlay Dark • Orange")
                    .color(WHITE),
            );

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(12.0);

            ui.label(
                egui::RichText::new("ABOUT")
                    .size(12.0)
                    .strong()
                    .color(ORANGE),
            );

            ui.label(
                egui::RichText::new("NovaPlay Windows Prototype")
                    .color(WHITE),
            );
            ui.label(
                egui::RichText::new("Version 2.7.0")
                    .color(MUTED),
            );
        });
    }
}

impl eframe::App for NovaPlayApp {
    fn update(
        &mut self,
        ctx: &egui::Context,
        frame: &mut eframe::Frame,
    ) {
        if self.native_hwnd.is_none() {
    self.native_hwnd = frame
        .window_handle()
        .ok()
        .and_then(|handle| match handle.as_raw() {
            RawWindowHandle::Win32(win32) => {
                Some(win32.hwnd.get() as isize)
            }
            _ => None,
        });
        }
        ctx.input(|input| {
            for event in &input.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    ..
                } = event
                {
                    self.last_key = format!("{:?}", key);
                }
            }
        });

        if let Some(gilrs) = &mut self.gilrs {
            while let Some(event) = gilrs.next_event() {
                match event.event {
                    EventType::Connected => {
                        self.gamepad_status = "Controller connected".into();
                    }

                    EventType::Disconnected => {
                        self.controller_state.buttons = 0;
                        self.controller_state.left_x = 0;
                        self.controller_state.left_y = 0;
                        self.controller_state.right_x = 0;
                        self.controller_state.right_y = 0;
                        self.gamepad_status = "Controller disconnected".into();
                    }

                    EventType::ButtonPressed(button, _) => {
                        let mask = match button {
                            gilrs::Button::South => BUTTON_CROSS,
                            gilrs::Button::East => BUTTON_MOON,
                            gilrs::Button::West => BUTTON_BOX,
                            gilrs::Button::North => BUTTON_PYRAMID,
                            gilrs::Button::DPadLeft => BUTTON_DPAD_LEFT,
                            gilrs::Button::DPadRight => BUTTON_DPAD_RIGHT,
                            gilrs::Button::DPadUp => BUTTON_DPAD_UP,
                            gilrs::Button::DPadDown => BUTTON_DPAD_DOWN,
                            gilrs::Button::LeftTrigger2 => BUTTON_L1,
                            gilrs::Button::RightTrigger2 => BUTTON_R1,
                            gilrs::Button::LeftThumb => BUTTON_L3,
                            gilrs::Button::RightThumb => BUTTON_R3,
                            gilrs::Button::Start => BUTTON_OPTIONS,
                            gilrs::Button::Select => BUTTON_SHARE,
                            gilrs::Button::Mode => BUTTON_PS,
                            _ => 0,
                        };

                        self.controller_state.buttons |= mask;
                        self.gamepad_status =
                            format!("Button pressed: {:?}", button);
                    }

                    EventType::ButtonReleased(button, _) => {
                        let mask = match button {
                            gilrs::Button::South => BUTTON_CROSS,
                            gilrs::Button::East => BUTTON_MOON,
                            gilrs::Button::West => BUTTON_BOX,
                            gilrs::Button::North => BUTTON_PYRAMID,
                            gilrs::Button::DPadLeft => BUTTON_DPAD_LEFT,
                            gilrs::Button::DPadRight => BUTTON_DPAD_RIGHT,
                            gilrs::Button::DPadUp => BUTTON_DPAD_UP,
                            gilrs::Button::DPadDown => BUTTON_DPAD_DOWN,
                            gilrs::Button::LeftTrigger2 => BUTTON_L1,
                            gilrs::Button::RightTrigger2 => BUTTON_R1,
                            gilrs::Button::LeftThumb => BUTTON_L3,
                            gilrs::Button::RightThumb => BUTTON_R3,
                            gilrs::Button::Start => BUTTON_OPTIONS,
                            gilrs::Button::Select => BUTTON_SHARE,
                            gilrs::Button::Mode => BUTTON_PS,
                            _ => 0,
                        };

                        self.controller_state.buttons &= !mask;
                        self.gamepad_status =
                            format!("Button released: {:?}", button);
                    }

                    EventType::AxisChanged(axis, value, _) => {
                        let axis_value =
                            (value.clamp(-1.0, 1.0) * 32767.0) as i16;

                        match axis {
                            gilrs::Axis::LeftStickX => {
                                self.controller_state.left_x = axis_value;
                            }
                            gilrs::Axis::LeftStickY => {
                                self.controller_state.left_y = axis_value;
                            }
                            gilrs::Axis::RightStickX => {
                                self.controller_state.right_x = axis_value;
                            }
                            gilrs::Axis::RightStickY => {
                                self.controller_state.right_y = axis_value;
                            }
                            _ => {}
                        }

                        self.gamepad_status =
                            format!("{:?}: {:.2}", axis, value);
                    }

                    _ => {
                        self.gamepad_status =
                            "Controller event detected".into();
                    }
                }
            }
        } else {
            self.gamepad_status =
                "Gamepad initialization unavailable".into();
        }

        egui::SidePanel::left("navigation")
            .exact_width(205.0)
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(16),
            )
            .show(ctx, |ui| {
                ui.add_space(12.0);

                ui.label(
                    egui::RichText::new("NOVAPLAY")
                        .size(25.0)
                        .strong()
                        .color(ORANGE),
                );

                ui.label(
                    egui::RichText::new("REMOTE PLAY")
                        .size(10.0)
                        .color(MUTED),
                );

                ui.add_space(30.0);

                self.navigation(ui, Page::Home, "⌂   Home");
                self.navigation(ui, Page::Consoles, "▣   Consoles");
                self.navigation(ui, Page::Controller, "◉   Controller");
                self.navigation(ui, Page::Settings, "⚙   Settings");

                ui.with_layout(
                    egui::Layout::bottom_up(egui::Align::LEFT),
                    |ui| {
                        ui.label(
                            egui::RichText::new("NovaPlay 2.7.0")
                                .size(11.0)
                                .color(MUTED),
                        );
                    },
                );
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(28),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.page {
                        Page::Home => self.home(ui),
                        Page::Consoles => self.consoles(ui),
                        Page::Controller => self.controller(ui),
                        Page::Settings => self.settings(ui),
                    }
                });
            });

        ctx.request_repaint();
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("NovaPlay")
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([800.0, 550.0]),
        ..Default::default()
    };

    eframe::run_native(
        "NovaPlay",
        options,
        Box::new(|_cc| Ok(Box::new(NovaPlayApp::default()))),
    )
}
