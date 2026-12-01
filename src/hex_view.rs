use crate::document::Document;
use eframe::egui::{self, Color32, RichText};

pub struct HexViewState {
    pub cursor: usize,
    pub anchor: Option<usize>,
    pub bytes_per_row: usize,
    pub ascii_focus: bool,
    pub high_nibble: bool,
    pub insert_mode: bool,
}

impl Default for HexViewState {
    fn default() -> Self {
        Self { cursor: 0, anchor: None, bytes_per_row: 32, ascii_focus: false, high_nibble: true, insert_mode: false }
    }
}

impl HexViewState {
    pub fn selection(&self) -> Option<(usize, usize)> {
        self.anchor.map(|a| (a.min(self.cursor), a.max(self.cursor)))
    }
    fn is_sel(&self, idx: usize) -> bool {
        idx == self.cursor || self.selection().is_some_and(|(s, e)| idx >= s && idx <= e)
    }
}

fn byte_cell(ui: &mut egui::Ui, label: String, bg: Option<Color32>) -> egui::Response {
    let mut rt = RichText::new(label).monospace();
    if let Some(c) = bg { rt = rt.background_color(c).color(Color32::WHITE); }
    ui.add(egui::Label::new(rt).sense(egui::Sense::click_and_drag()))
}

fn sel_bg(state: &HexViewState, idx: usize, ascii: bool) -> Option<Color32> {
    if !state.is_sel(idx) { return None; }
    let primary = ascii == state.ascii_focus;
    Some(if primary { Color32::from_rgb(50, 90, 160) } else { Color32::from_rgb(180, 110, 30) })
}

fn handle_mouse(ui: &egui::Ui, resp: &egui::Response, state: &mut HexViewState, idx: usize, ascii: bool) {
    let (pressed, down, shift, pos) = ui.input(|i| (
        i.pointer.primary_pressed(), i.pointer.primary_down(), i.modifiers.shift, i.pointer.interact_pos(),
    ));
    if !pos.is_some_and(|p| resp.rect.contains(p)) { return; }
    if pressed {
        if shift { state.anchor.get_or_insert(state.cursor); } else { state.anchor = None; }
        state.cursor = idx;
        state.ascii_focus = ascii;
        state.high_nibble = true;
    } else if down && idx != state.cursor && ascii == state.ascii_focus {
        state.anchor.get_or_insert(state.cursor);
        state.cursor = idx;
    }
}

pub fn render_hex_view(ui: &mut egui::Ui, doc: &Document, state: &mut HexViewState) {
    let bpr = state.bytes_per_row.max(1);
    let rows = (doc.len() + bpr - 1).max(1) / bpr;
    let row_h = ui.text_style_height(&egui::TextStyle::Monospace) + 4.0;
    let half_h = ((ui.available_height() - 16.0) * 0.5).max(80.0);
    egui::ScrollArea::vertical().id_salt("hex_pane").max_height(half_h).auto_shrink([false, false])
        .show_rows(ui, row_h, rows, |ui, range| {
        for row in range {
            let base = row * bpr;
            ui.horizontal(|ui| {
                ui.monospace(RichText::new(format!("{base:08X}:")).color(Color32::GRAY));
                for col in 0..bpr {
                    if col > 0 && col % 8 == 0 { ui.add_space(6.0); }
                    let idx = base + col;
                    if idx < doc.len() {
                        let resp = byte_cell(ui, format!("{:02X}", doc.data[idx]), sel_bg(state, idx, false));
                        handle_mouse(ui, &resp, state, idx, false);
                    }
                }
            });
        }
    });
    ui.separator();
    egui::ScrollArea::vertical().id_salt("ascii_pane").max_height(half_h).auto_shrink([false, false])
        .show_rows(ui, row_h, rows, |ui, range| {
        for row in range {
            let base = row * bpr;
            ui.horizontal(|ui| {
                ui.monospace(RichText::new(format!("{base:08X}:")).color(Color32::GRAY));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for col in 0..bpr {
                        let idx = base + col;
                        if idx >= doc.len() { break; }
                        let b = doc.data[idx];
                        let ch = if b.is_ascii_graphic() || b == b' ' { b as char } else { '.' };
                        let resp = byte_cell(ui, ch.to_string(), sel_bg(state, idx, true));
                        handle_mouse(ui, &resp, state, idx, true);
                    }
                });
            });
        }
    });
}
