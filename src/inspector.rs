use crate::document::Document;
use eframe::egui;

#[derive(Default)]
pub struct InspectorState {
    pub big_endian: bool,
}

macro_rules! read_num {
    ($b:expr, $t:ty, $be:expr) => {
        $b.get(..std::mem::size_of::<$t>())
            .map(|s| {
                let arr = s.try_into().unwrap();
                if $be { <$t>::from_be_bytes(arr) } else { <$t>::from_le_bytes(arr) }
            })
            .map(|v| v.to_string())
            .unwrap_or_else(|| "-".into())
    };
}

pub fn show_inspector(ctx: &egui::Context, doc: &Document, cursor: usize, state: &mut InspectorState) {
    let b = doc.data.get(cursor..).unwrap_or(&[]);
    egui::SidePanel::right("inspector")
        .resizable(true)
        .default_width(220.0)
        .width_range(180.0..=320.0)
        .show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.heading("Inspector");
            let lbl = if state.big_endian { "BE" } else { "LE" };
            if ui.button(lbl).clicked() { state.big_endian = !state.big_endian; }
        });
        ui.separator();
        let be = state.big_endian;
        egui::ScrollArea::horizontal().show(ui, |ui| {
            egui::Grid::new("insp_grid").striped(true).show(ui, |ui| {
                let rows: [(&str, String); 11] = [
                    ("u8", b.first().map(|v| v.to_string()).unwrap_or("-".into())),
                    ("i8", b.first().map(|v| (*v as i8).to_string()).unwrap_or("-".into())),
                    ("bin", b.first().map(|v| format!("{v:08b}")).unwrap_or("-".into())),
                    ("u16", read_num!(b, u16, be)), ("i16", read_num!(b, i16, be)),
                    ("u32", read_num!(b, u32, be)), ("i32", read_num!(b, i32, be)),
                    ("u64", read_num!(b, u64, be)), ("i64", read_num!(b, i64, be)),
                    ("f32", read_num!(b, f32, be)), ("f64", read_num!(b, f64, be)),
                ];
                for (k, v) in rows { ui.monospace(k); ui.monospace(v); ui.end_row(); }
            });
        });
    });
}
