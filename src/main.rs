#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod pdf;

use eframe::egui;

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("PDF Speed Tools")
        .with_inner_size([480.0, 310.0])
        .with_min_inner_size([420.0, 270.0])
        .with_maximize_button(false);

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(
        "PDF Speed Tools",
        options,
        Box::new(|_cc| Ok(Box::<app::PdfUnlockApp>::default())),
    )
}
