use crate::{document::Document, hex_view::HexViewState};
use eframe::egui;

#[derive(Default)]
pub struct SearchState {
    pub goto_text: String,
}

pub fn show_search_bar(ctx: &egui::Context, doc: &Document, view: &mut HexViewState, st: &mut SearchState) {
    egui::TopBottomPanel::top("search").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label("Go to:");
            ui.add(egui::TextEdit::singleline(&mut st.goto_text).desired_width(110.0));
            if ui.button("Go").clicked() {
                let s = st.goto_text.trim();
                let off = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"))
                    .and_then(|h| usize::from_str_radix(h, 16).ok()).or_else(|| s.parse().ok());
                if let Some(o) = off.filter(|&o| o < doc.len()) { view.cursor = o; view.anchor = None; }
            }
        });
    });
}
