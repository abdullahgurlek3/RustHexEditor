use crate::document::Document;
use crate::hex_view::HexViewState;
use crate::history::EditOp;
use eframe::egui::{self, Event, Key};

pub fn handle_editor_input(ctx: &egui::Context, doc: &mut Document, state: &mut HexViewState) {
    let bpr = state.bytes_per_row.max(1);
    let len = doc.len();
    ctx.input(|i| {
        if i.key_pressed(Key::Insert) { state.insert_mode = !state.insert_mode; }
        let mv = i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowRight)
            || i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::ArrowDown);
        if mv { if i.modifiers.shift { state.anchor.get_or_insert(state.cursor); } else { state.anchor = None; } }
        if i.key_pressed(Key::ArrowLeft) && state.cursor > 0 { state.cursor -= 1; state.high_nibble = true; }
        if i.key_pressed(Key::ArrowRight) && state.cursor + 1 < len { state.cursor += 1; state.high_nibble = true; }
        if i.key_pressed(Key::ArrowUp) && state.cursor >= bpr { state.cursor -= bpr; state.high_nibble = true; }
        if i.key_pressed(Key::ArrowDown) && state.cursor + bpr < len { state.cursor += bpr; state.high_nibble = true; }
        if (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(Key::C) && len > 0 {
            let (s, e) = state.selection().unwrap_or((state.cursor, state.cursor));
            let slice = &doc.data[s..=e.min(len - 1)];
            let txt = if state.ascii_focus { String::from_utf8_lossy(slice).into_owned() }
                else { slice.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ") };
            ctx.copy_text(txt);
        }
        if i.key_pressed(Key::Backspace) && state.cursor > 0 && state.cursor <= len {
            state.cursor -= 1;
            doc.apply_op(EditOp::Delete { offset: state.cursor, byte: doc.data[state.cursor] });
        }
        if i.modifiers.command || i.modifiers.ctrl { return; }
        for ev in &i.events {
            if let Event::Text(t) = ev { t.chars().for_each(|c| apply_char(doc, state, c)); }
        }
    });
}

fn apply_char(doc: &mut Document, state: &mut HexViewState, ch: char) {
    if state.ascii_focus && ch.is_ascii() && !ch.is_control() {
        if state.insert_mode || state.cursor >= doc.len() {
            doc.apply_op(EditOp::Insert { offset: state.cursor.min(doc.len()), byte: ch as u8 });
            state.cursor += 1;
        } else {
            doc.apply_op(EditOp::Overwrite { offset: state.cursor, old: doc.data[state.cursor], new: ch as u8 });
            if state.cursor + 1 < doc.len() { state.cursor += 1; }
        }
        return;
    }
    if let Some(nib) = ch.to_digit(16).map(|d| d as u8) {
        if state.insert_mode && state.high_nibble {
            doc.apply_op(EditOp::Insert { offset: state.cursor, byte: nib << 4 });
            state.high_nibble = false;
        } else if state.cursor < doc.len() {
            let old = doc.data[state.cursor];
            let new = if state.high_nibble { (nib << 4) | (old & 0x0F) } else { (old & 0xF0) | nib };
            doc.apply_op(EditOp::Overwrite { offset: state.cursor, old, new });
            state.high_nibble = !state.high_nibble;
            if state.high_nibble && state.cursor + 1 < doc.len() { state.cursor += 1; }
        }
    }
}
