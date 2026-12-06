<p align="center"><img src="assets/icon.png" width="96" alt="Plano icon"></p>

# Plano

[Website](https://eyversp.github.io/plano/) · [Download](https://github.com/eyversp/plano/releases/latest) · [Leer en español](README-ES.md)

Plano is a free Markdown editor for Windows. You write on one side and read the rendered document on the other, and you can switch to a reading-only or an editing-only view at any time. It runs offline and only touches the files you choose.

![Split view](assets/screenshots/dividido-claro-en.png)
![Find and replace](assets/screenshots/buscar-oscuro-en.png)

## How it works

Open a file with Ctrl+O, drop a `.md` on the window or pass its path on the command line (`plano.exe notes.md`). The preview updates as you type. Nothing is written to disk until you save, and Plano asks before discarding unsaved changes, including when you close the window.

## Features

- Read, Split and Edit views (Ctrl+E cycles between them).
- Find and replace with optional case matching, F3 and Shift+F3 to move between matches.
- Formatting buttons and shortcuts for bold, italic, links, headings, lists, quotes and code.
- Export to a standalone HTML page. Raw HTML inside the Markdown is escaped, so a file from someone else cannot run code in the exported page.
- Words, characters, lines and estimated reading time in the status bar.
- Ten recent documents, drag and drop, line endings preserved. Files that are not UTF-8 open as Latin-1 and are saved as UTF-8.
- English and Spanish, light and dark themes.

Shortcuts: Ctrl+O open, Ctrl+S save, Ctrl+Shift+S save as, Ctrl+N new, Ctrl+F find, Ctrl+E switch view, Ctrl+Shift+E export HTML, Ctrl+B / I / K bold / italic / link, Ctrl+1 to 3 headings (Ctrl+0 clears), Ctrl+Shift+L list.

## Why Plano

[Typora](https://support.typora.io/purchase) is a polished editor, but it is paid after a 15-day trial. Notepad in Windows 11 [now supports basic Markdown formatting](https://blogs.windows.com/windows-insider/2025/05/30/text-formatting-in-notepad-begin-rolling-out-to-windows-insiders/) and switches between a formatted and a syntax view. Plano is free and open source, and shows the source and the rendered result side by side. The comparison is on the [website](https://eyversp.github.io/plano/#why).

## Privacy and data

Plano never connects to the internet. Settings and the list of recent files are stored in `%APPDATA%\plano\ajustes.json`. Your documents are written only when you save.

## Run locally

Download the zip from the [latest release](https://github.com/eyversp/plano/releases/latest), unzip it and open `plano.exe`. To build from source, run `start.bat` or `cargo run --release` (Rust stable).

## Build and test

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## License

MIT. See [LICENSE](LICENSE).
