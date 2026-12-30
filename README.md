# PDF Monk Desktop

Pure-Rust cross-platform desktop toolkit for **Linux**, **Windows**, and **macOS**, built with [`egui`](https://github.com/emilk/egui) / `eframe` and `pdf_monk_core`.

- **100% Local & Offline** — zero cloud uploads, zero telemetry.
- **Native Performance** — single compact executable per platform (`opt-level = "z"`, LTO, stripped).
- **Android App & Core:** [yNeer/Pdf.Monk](https://github.com/yNeer/Pdf.Monk)
- **Community:** [t.me/PDFmonk](https://t.me/PDFmonk) · [@Pdfmonkbot](https://t.me/Pdfmonkbot)

## Workspace Crates

| Crate | Description |
| :--- | :--- |
| `pdf_monk_core` | Pure-Rust PDF operations (`lopdf`), image processing (`image`/`imageproc`), vault & metadata |
| `pdf_monk_app` | Cross-platform desktop GUI (`pdf-monk-app`) built on `eframe` / `egui` |
| `pdf_monk_cli` | Command-line interface for headless PDF automation |

## Building from Source

### Prerequisites
- Rust stable toolchain (`rustup`): https://rustup.rs

### Linux (Ubuntu / Debian)
```bash
sudo apt-get update && sudo apt-get install -y \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
  libxkbcommon-dev libgl1-mesa-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev pkg-config

cargo build --release -p pdf_monk_app -p pdf_monk_cli
./target/release/pdf-monk-app
```

### Windows (MSVC)
```powershell
cargo build --release -p pdf_monk_app -p pdf_monk_cli
.\target\release\pdf-monk-app.exe
```
Release builds enable `windows_subsystem = "windows"` so the GUI launches cleanly without a console window.

### macOS (Apple Silicon & Intel)
```bash
cargo build --release -p pdf_monk_app -p pdf_monk_cli
./target/release/pdf-monk-app
```

## Prebuilt Binaries

Every push to `main` builds artifacts via GitHub Actions for:
- **Linux** (`x86_64-unknown-linux-gnu`)
- **Windows** (`x86_64-pc-windows-msvc`)
- **macOS Intel** (`x86_64-apple-darwin`)
- **macOS Apple Silicon** (`aarch64-apple-darwin`)

Tagging a release (`git tag v0.2.0 && git push --tags`) automatically publishes downloadable archives on the GitHub **Releases** page.

## License

Licensed under **Apache-2.0**.
