#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod pdf;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PDF Speed Tools")
            .with_inner_size([480.0, 310.0])
            .with_min_inner_size([420.0, 270.0])
            .with_maximize_button(false),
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
