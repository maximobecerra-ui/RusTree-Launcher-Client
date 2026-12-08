#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod runner;
mod versions;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([720.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RusTree Launcher",
        native_options,
        Box::new(|creation_context| {
            Ok(Box::new(app::RusTreeApp::new(creation_context)))
        }),
    )
}
