use crate::document::Document;
use eframe::egui::{self, Color32, RichText};

pub struct HexViewState {
    pub cursor: usize,
    pub bytes_per_row: usize,
    pub ascii_focus: bool,
    pub high_nibble: bool,
    pub insert_mode: bool,
}

impl Default for HexViewState {
    fn default() -> Self {
        Self { cursor: 0, bytes_per_row: 16, ascii_focus: false, high_nibble: true, insert_mode: false }
    }
}

fn byte_cell(ui: &mut egui::Ui, label: String, selected: bool) -> bool {
    let mut rt = RichText::new(label).monospace();
    if selected { rt = rt.background_color(Color32::from_rgb(50, 90, 160)).color(Color32::WHITE); }
    ui.selectable_label(false, rt).clicked()
}

pub fn render_hex_view(ui: &mut egui::Ui, doc: &Document, state: &mut HexViewState) {
    let bpr = state.bytes_per_row.max(1);
    let rows = (doc.len() + bpr - 1).max(1) / bpr;
    let row_h = ui.text_style_height(&egui::TextStyle::Monospace) + 4.0;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, row_h, rows, |ui, range| {
        for row in range {
            let base = row * bpr;
            ui.horizontal(|ui| {
                ui.monospace(RichText::new(format!("{base:08X}:")).color(Color32::GRAY));
                for col in 0..bpr {
                    if col == 8 { ui.add_space(6.0); }
                    let idx = base + col;
                    if idx < doc.len() && byte_cell(ui, format!("{:02X}", doc.data[idx]), idx == state.cursor) {
                        state.cursor = idx;
                        state.ascii_focus = false;
                        state.high_nibble = true;
                    } else if idx >= doc.len() { ui.monospace("  "); }
                }
                ui.add_space(10.0);
                for col in 0..bpr {
                    let idx = base + col;
                    if idx >= doc.len() { break; }
                    let b = doc.data[idx];
                    let ch = if b.is_ascii_graphic() || b == b' ' { b as char } else { '.' };
                    if byte_cell(ui, ch.to_string(), idx == state.cursor) {
                        state.cursor = idx;
                        state.ascii_focus = true;
                    }
                }
            });
        }
    });
}
