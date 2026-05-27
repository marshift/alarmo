use alarmo::{AlarmMode, get_authorization, set_alarm_mode};
use eframe::egui;
use egui_alignments::center_horizontal;
use std::env;

fn main() -> eframe::Result {
    let username = env::var("ALARMO_USERNAME").expect("ALARMO_USERNAME not set");
    let password = env::var("ALARMO_PASSWORD").expect("ALARMO_PASSWORD not set");
    let auth =
        get_authorization(username.as_str(), password.as_str()).expect("Authentication failed");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([256.0, 64.0])
            .with_resizable(false)
            .with_maximize_button(false),
        ..Default::default()
    };

    eframe::run_ui_native("alarmo", options, move |ui, _frame| {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            center_horizontal(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    if ui.button("Arm").clicked() {
                        set_alarm_mode(&auth, AlarmMode::Arm).unwrap();
                    }
                    if ui.button("Disarm").clicked() {
                        set_alarm_mode(&auth, AlarmMode::Disarm).unwrap();
                    }
                })
            })
        });
    })
}
