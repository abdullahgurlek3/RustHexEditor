mod document;
mod editor;
mod file_menu;
mod hex_view;
mod history;
mod inspector;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 720.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Rust Hex Editor",
        options,
        Box::new(|_cc| Ok(Box::new(HexApp::default()))),
    )
}

struct HexApp {
    doc: document::Document,
    view: hex_view::HexViewState,
    insp: inspector::InspectorState,
}

impl Default for HexApp {
    fn default() -> Self {
        let sample = b"Rust Hex Editor - Sample Buffer!\x00\x01\x02\x03\xDE\xAD\xBE\xEF".to_vec();
        Self { doc: document::Document::from_bytes(sample, None), view: Default::default(), insp: Default::default() }
    }
}

impl eframe::App for HexApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        file_menu::show_file_menu(ctx, &mut self.doc, &mut self.view.cursor);
        editor::handle_editor_input(ctx, &mut self.doc, &mut self.view);
        inspector::show_inspector(ctx, &self.doc, self.view.cursor, &mut self.insp);
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            let mode = if self.view.insert_mode { "INS" } else { "OVR" };
            let pane = if self.view.ascii_focus { "ASCII" } else { "HEX" };
            let dirty = if self.doc.dirty { " *" } else { "" };
            let sel = self.view.selection().map(|(s, e)| format!(" | Sel: {} B", e - s + 1)).unwrap_or_default();
            ui.label(format!("Offset: 0x{:08X} | Size: {} B{sel} | {mode} | {pane}{dirty}", self.view.cursor, self.doc.len()));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            hex_view::render_hex_view(ui, &self.doc, &mut self.view);
        });
    }
}
