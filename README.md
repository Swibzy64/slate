<div align="center">

<img src="assets/slate-logo.png" alt="Slate logo" width="84" height="84" />

# Slate

**A fast, ultra-lightweight tabbed notepad for Windows & Linux.**

Pure Win32 on Windows (~190 KB, ~5 MB RAM) · Native GTK3 on Linux (~250 KB, zero extra crates) · Zero AI, zero bloat.

[Features](#features) · [Download](#download) · [Shortcuts](#shortcuts) · [Build](#build-from-source) · [Compatibility](#compatibility)

![Release](https://img.shields.io/github/v/release/Swibzy64/slate?color=34d399&label=download)
![License](https://img.shields.io/badge/license-MIT-3b82f6)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-0ea5e9)
![Build](https://img.shields.io/github/actions/workflow/status/Swibzy64/slate/release.yml?label=CI)

<br />

<img src="assets/screenshot.png" alt="Slate screenshot" width="820" />

</div>

---

Free, open source, and yours to run on both **Windows** and **Linux**. Open `.txt` or code files in tabs, drag and drop files or folders straight onto the window, copy everything in one click, print cleanly, and save to dozens of file formats with instant startup.

## Features

- **Ultra-lightweight native backends** — pure Win32 `windows-sys` on Windows (~190 KB `.exe`, ~5 MB private RAM) and direct GTK3 FFI on Linux (zero extra Rust crates, works on X11 & Wayland)
- **Tabbed editing** — open multiple files side by side, drag tabs left/right to reorder, right-click tabs (Close, Close Others, Close to Right, Copy File Path, Open Containing Folder), `+` / `×` tab controls, middle-click to close, and confirmation before closing the last tab
- **Recent files (`File → Recent`)** — quick access to your last 10 opened or saved files (stored right alongside `slate` in portable mode)
- **Drag & drop anywhere** — drop `.txt`, code files, or entire folders directly onto the window (even over the editor area) to open them in tabs; handles UTF-8, UTF-8 BOM, UTF-16 LE/BE, ANSI, and `LF` / `CRLF`
- **One-click Copy all** — hit **Copy all** in the top bar (or press `Ctrl+Shift+C`) to copy the entire active tab without losing your cursor or scroll position
- **Print (`File → Print...` / `Ctrl+P`)** — native Windows & Linux print dialogs with automatic word-wrapped pagination
- **Always on top (`Alt+P`) & Line endings (`CRLF` ↔ `LF`)** — pin Slate above other windows, or click `Windows (CRLF)` / `Unix (LF)` in the status bar to switch line endings before saving
- **Accent color presets (`View → Accent`)** — switch between Mint, Amber, Ice Blue, Violet, Rose, and Monochrome
- **OS integration** — toggle **Open with Slate** in Windows Explorer's right-click menu or **Add to App Launcher (.desktop)** on Linux (per-user, no admin/root required)
- **Multi-format Save & Open** — defaults to Plain Text (`.txt`) with native file filters for `.md`, `.json`, `.yaml`, `.toml`, `.csv`, `.xml`, `.html`, `.css`, `.js`, `.ts`, `.rs`, `.py`, `.sql`, `.log`, `.ini`, scripts, and `*.*`

## Download

### Windows
1. Grab `slate.exe` (standalone) or `Slate-Portable.zip` (portable folder) from the [Latest Release](https://github.com/Swibzy64/slate/releases/latest).
2. Double-click `slate.exe` to launch — no installer, no admin rights, and no registry writes.

Or download straight to your Desktop with PowerShell:

```powershell
irm https://github.com/Swibzy64/slate/releases/latest/download/slate.exe -OutFile "$env:USERPROFILE\Desktop\slate.exe"
```

### Linux (x86_64)
Grab `slate-linux-x86_64` (or `Slate-Portable-Linux.tar.gz`) from the [Latest Release](https://github.com/Swibzy64/slate/releases/latest):

```sh
curl -L https://github.com/Swibzy64/slate/releases/latest/download/slate-linux-x86_64 -o slate
chmod +x slate
./slate
```

*(Requires GTK3, pre-installed on most Linux desktops; on minimal distros install `libgtk-3-0`.)*

## Shortcuts

<details>
<summary>Keyboard & mouse shortcuts</summary>

| Shortcut | Action |
| --- | --- |
| `Ctrl+T` / `Ctrl+N` | New tab |
| `Ctrl+W` / Middle-click tab | Close current tab (prompts on last tab) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / Previous tab |
| Drag tab left / right | Reorder tabs |
| Right-click tab | Tab menu (Close, Close Others, Copy Path, Open Folder) |
| `Ctrl+O` (or Drag & Drop) | Open file(s) or folder |
| `Ctrl+S` | Save |
| `Ctrl+Shift+S` | Save as... |
| `Ctrl+P` | Print... |
| `Ctrl+Shift+C` / **Copy all** button | Copy entire tab to clipboard |
| `Ctrl+A` | Select all |
| `Ctrl++` / `Ctrl+-` | Zoom text in / out |
| `Alt+P` | Toggle Always on top |
| `Alt+Up` / `Alt+Down` | Increase / decrease window opacity |
| Click `CRLF` / `LF` in status bar | Toggle line endings |

</details>

## Supported Formats

<details>
<summary>File formats available in Open / Save dialogs (defaults to .txt)</summary>

- **Plain Text** (`*.txt`) — default
- **Markdown** (`*.md`, `*.markdown`)
- **Data & Config** (`*.json`, `*.yaml`, `*.yml`, `*.toml`, `*.csv`, `*.xml`, `*.ini`, `*.cfg`, `*.conf`, `*.env`, `*.log`)
- **Web** (`*.html`, `*.htm`, `*.css`, `*.js`, `*.mjs`, `*.cjs`, `*.ts`, `*.tsx`)
- **Code & Scripts** (`*.rs`, `*.py`, `*.sql`, `*.ps1`, `*.bat`, `*.cmd`, `*.sh`)
- **All Files** (`*.*`)

</details>

## Build from Source

<details>
<summary>Requirements & build commands</summary>

- **Windows**: Windows 10 / 11 (x64), Rust (`stable` MSVC) + Windows SDK (`rc.exe`)
- **Linux**: x64 Linux, Rust (`stable`) + GTK3 dev (`sudo apt install libgtk-3-dev`)

```sh
git clone https://github.com/Swibzy64/slate.git
cd slate
cargo build --release
```

The release binary is output to `target/release/slate.exe` (Windows) or `target/release/slate` (Linux).

</details>

## How It Works

<details>
<summary>Architecture overview</summary>

- [src/main.rs](src/main.rs) — Dispatches to the native OS backend (`win32_app` or `linux_app`).
- [src/win32_app.rs](src/win32_app.rs) — Pure Win32 window loop, double-buffered dirty-region GDI painting, cached brushes/pens, subclassed `EDIT` controls, O(1) caret `Ln / Col`, native printing, and per-user Explorer context menu.
- [src/linux_app.rs](src/linux_app.rs) — Direct GTK3 FFI (`gtk-3`, `gdk-3`, `pangocairo-1.0`) with zero external Rust crates: CSS-styled dark `GtkNotebook` + `GtkTextView`, native `GtkFileChooserNative`, `GtkPrintOperation`, and `.desktop` launcher toggle.
- [src/formats.rs](src/formats.rs) — Shared file format filters, format labels, encoding decoder (UTF-8 / UTF-16 LE & BE / ANSI), and `CRLF` / `LF` helpers.
- [build.rs](build.rs) — Embeds [assets/slate.ico](assets/slate.ico) and version metadata into Windows builds via `winresource`.

</details>

## Compatibility

| Requirement | Windows | Linux |
| --- | --- | --- |
| Operating System | Windows 10 / 11 (x64) | Linux x64 (X11 & Wayland, GTK3) |
| Binary Size | ~190 KB standalone `.exe` | ~250 KB ELF binary |
| Memory | ~5 MB private RAM | Lightweight native GTK3 |
| Privileges | Standard user (no admin) | Standard user (no root) |
| Portability | 100% portable | 100% portable |

## Help

[Releases](https://github.com/Swibzy64/slate/releases) · [Report a bug](https://github.com/Swibzy64/slate/issues) · [How it works](#how-it-works) · [Contribute](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT License](LICENSE)
