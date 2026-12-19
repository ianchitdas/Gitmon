#![windows_subsystem = "windows"]

mod app;
mod creature;
mod github;
mod models;
mod sprites;
mod storage;
mod trade;

use app::GitMonApp;
use eframe::egui::Vec2;

fn load_app_icon() -> Option<eframe::egui::IconData> {
    let bytes = include_bytes!("../assets/gitmon_icon.png");
    eframe::icon_data::from_png_bytes(bytes).ok()
}

fn main() -> eframe::Result<()> {
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("GitMon — Pixel Arcade")
        .with_inner_size(Vec2::new(980.0, 720.0))
        .with_min_inner_size(Vec2::new(720.0, 560.0));

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "GitMon",
        options,
        Box::new(|cc| Ok(Box::new(GitMonApp::new(cc)))),
    )
}
