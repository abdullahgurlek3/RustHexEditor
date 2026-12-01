use crate::{document::Document, hex_view::HexViewState};
use eframe::egui;

#[derive(Default)]
pub struct SearchState {
    pub query: String,
    pub hex_mode: bool,
    pub goto_text: String,
    pub status: String,
}

fn parse_hex(s: &str) -> Option<Vec<u8>> {
    let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.is_empty() || clean.len() % 2 != 0 { return None; }
    (0..clean.len()).step_by(2).map(|i| u8::from_str_radix(&clean[i..i + 2], 16).ok()).collect()
}

fn find_next(data: &[u8], pat: &[u8], start: usize) -> Option<usize> {
    if pat.is_empty() || pat.len() > data.len() { return None; }
    let s = start.min(data.len());
    data[s..].windows(pat.len()).position(|w| w == pat).map(|p| s + p)
        .or_else(|| data[..s].windows(pat.len()).position(|w| w == pat))
}

pub fn show_search_bar(ctx: &egui::Context, doc: &Document, view: &mut HexViewState, st: &mut SearchState) {
    egui::TopBottomPanel::top("search").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label("Find:");
            ui.add(egui::TextEdit::singleline(&mut st.query).desired_width(140.0));
            ui.checkbox(&mut st.hex_mode, "Hex");
            if ui.button("Next").clicked() {
                let pat = if st.hex_mode { parse_hex(&st.query) } else { Some(st.query.as_bytes().to_vec()) };
                match pat.and_then(|p| find_next(&doc.data, &p, view.cursor + 1).map(|i| (i, p.len()))) {
                    Some((i, n)) => { view.cursor = i; view.anchor = Some(i + n - 1); st.status = format!("@ 0x{i:X}"); }
                    None => st.status = "Not found".into(),
                }
            }
            ui.separator();
            ui.label("Go to:");
            ui.add(egui::TextEdit::singleline(&mut st.goto_text).desired_width(90.0));
            if ui.button("Go").clicked() {
                let s = st.goto_text.trim();
                let off = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"))
                    .and_then(|h| usize::from_str_radix(h, 16).ok()).or_else(|| s.parse().ok());
                if let Some(o) = off.filter(|&o| o < doc.len()) { view.cursor = o; view.anchor = None; }
            }
            ui.label(&st.status);
        });
    });
}
