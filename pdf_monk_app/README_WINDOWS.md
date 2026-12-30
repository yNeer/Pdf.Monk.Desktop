# PDF Monk — Pure Rust Windows App

Build the native Windows GUI (`pdf-monk-app.exe`) using the exact same `egui` / `eframe` UI and `pdf_monk_core` engine.

## Build on Windows (Recommended)
```powershell
cd rust
cargo build --release -p pdf_monk_app
```
Output executable:
```
rust\target\release\pdf-monk-app.exe
```
The release binary uses `#![windows_subsystem = "windows"]`, so it launches cleanly as a standalone desktop window with no console popup.

## Cross-Compile from Linux
```bash
sudo apt-get install -y gcc-mingw-w64-x86-64
rustup target add x86_64-pc-windows-gnu
cd rust
cargo build --release -p pdf_monk_app --target x86_64-pc-windows-gnu
```
Output:
```
rust/target/x86_64-pc-windows-gnu/release/pdf-monk-app.exe
```

## Run on Linux Desktop
```bash
cd rust
cargo run --release -p pdf_monk_app
```

## Web App (Same UI)
Open `docs/web/index.html` locally or via GitHub Pages (`/web/`) — 100% client-side offline in any browser with zero server uploads.
