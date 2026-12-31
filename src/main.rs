#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![expect(rustdoc::missing_crate_level_docs)] // it's an example

use std::process::Command;

use eframe::egui;

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([220.0, 75.0])
        .with_app_id("shut").with_decorations(false).with_transparent(true),
        ..Default::default()
    };

    let _ = eframe::run_native("Shut", options, Box::new(|cc| Ok(Box::new(Shut::new(cc)))));
}

#[derive(Default)]
struct Shut {}

impl Shut {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Self::default()
    }
}

impl eframe::App for Shut {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let height = ui.available_height();
            ui.spacing_mut().button_padding = egui::vec2(15.0, 15.0);
            let icon_cancel = egui::include_image!("../assets/cancel.svg");
            let icon_reboot = egui::include_image!("../assets/reboot.svg");
            let icon_shutdown = egui::include_image!("../assets/shutdown.svg");
            ui.columns(3, |cols| {
                if cols[0].add_sized([cols[0].available_width(), height], egui::Button::new(icon_cancel)).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if cols[1].add_sized([cols[1].available_width(), height], egui::Button::new(icon_reboot)).clicked() {
                    let _ = Command::new("sh").arg("-c").arg("systemctl reboot").spawn();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                if cols[2].add_sized([cols[2].available_width(), height], egui::Button::new(icon_shutdown)).clicked() {
                    let _ = Command::new("sh").arg("-c").arg("systemctl poweroff").spawn();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    }
}