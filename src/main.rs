mod document;
mod editor;
mod hex_view;
mod history;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Rust Hex Editor",
        options,
        Box::new(|_cc| Ok(Box::new(PlaceholderApp))),
    )
}

struct PlaceholderApp;

impl eframe::App for PlaceholderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Rust Hex Editor");
        });
    }
}
