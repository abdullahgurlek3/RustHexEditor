# Rust Hex Editor

A native desktop Hex Viewer built in Rust with [`eframe`](https://crates.io/crates/eframe) (`egui`) and [`rfd`](https://crates.io/crates/rfd).

## Features
- **3-Pane Virtualized View**: Offset, Hex (8-byte grouped), and ASCII columns.
- **File Loading**: `File → Open...` and drag-and-drop onto the window.
- **Selection**: Click-and-drag or `Shift+Click` across Hex and ASCII panes with selection size in the status bar.
- **Data Inspector**: Live decoding at cursor (`u8`–`u64`, `i8`–`i64`, `f32`, `f64`, binary) with `LE` / `BE` endianness toggle.

## Build & Run
```zsh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build
cargo run
```

## Project Structure
- `src/main.rs` — App entry point, window setup, and status bar
- `src/document.rs` — Byte buffer and file I/O
- `src/file_menu.rs` — Top `File` menu and drag-and-drop handler
- `src/hex_view.rs` — Virtualized Hex/ASCII grid and mouse selection
- `src/inspector.rs` — Right-hand Data Inspector sidebar
- `src/history.rs` — Undo/redo operation model
