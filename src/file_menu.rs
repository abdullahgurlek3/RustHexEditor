use crate::document::Document;
use eframe::egui::{self, Key};

pub fn show_file_menu(ctx: &egui::Context, doc: &mut Document, cursor: &mut usize) {
    let (open_cmd, save_cmd) = ctx.input(|i| {
        (i.modifiers.command && i.key_pressed(Key::O), i.modifiers.command && i.key_pressed(Key::S))
    });
    if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone())) {
        if let Ok(d) = Document::open(path) { *doc = d; *cursor = 0; }
    }
    let mut do_open = open_cmd;
    let mut do_save = save_cmd;
    let mut do_save_as = false;
    egui::TopBottomPanel::top("menu").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New").clicked() { *doc = Document::default(); *cursor = 0; ui.close_menu(); }
                if ui.button("Open...  (Cmd+O)").clicked() { do_open = true; ui.close_menu(); }
                if ui.button("Save     (Cmd+S)").clicked() { do_save = true; ui.close_menu(); }
                if ui.button("Save As...").clicked() { do_save_as = true; ui.close_menu(); }
            });
        });
    });
    if do_open {
        if let Some(p) = rfd::FileDialog::new().pick_file() {
            if let Ok(d) = Document::open(p) { *doc = d; *cursor = 0; }
        }
    }
    if do_save && doc.save().is_err() { do_save_as = true; }
    if do_save_as {
        if let Some(p) = rfd::FileDialog::new().save_file() { let _ = doc.save_as(p); }
    }
}
