<div align="center">

<img src="assets/slate-logo.png" alt="Slate logo" width="84" height="84" />

# Slate

**A fast, ultra-lightweight tabbed notepad for Windows.**

Pure Win32 Rust — ~155 KB binary, ~5 MB private RAM, zero AI, zero bloat.

[Features](#features) · [Download](#download) · [Shortcuts](#shortcuts) · [Build](#build-from-source) · [Compatibility](#compatibility)

![Release](https://img.shields.io/github/v/release/Swibzy64/slate?color=34d399&label=download)
![License](https://img.shields.io/badge/license-MIT-3b82f6)
![Platform](https://img.shields.io/badge/platform-Windows-0ea5e9)
![Build](https://img.shields.io/github/actions/workflow/status/Swibzy64/slate/release.yml?label=CI)

<br />

<img src="assets/screenshot.png" alt="Slate screenshot" width="820" />

</div>

---

Free, open source, and yours to run. Open `.txt` or code files in tabs, drag and drop files straight onto the window, copy everything in one click, and save to dozens of file formats with instant startup.

## Features

- **Pure Win32 Rust** — built directly on `windows-sys` with zero GPU frameworks, zero Electron/WebView, and no runtime dependencies (~155 KB `.exe`, ~5 MB private RAM)
- **Tabbed editing** — open multiple files side by side, drag tabs left/right to reorder, right-click tabs (Close, Close Others, Close to Right, Copy File Path, Open Containing Folder), `+` / `×` tab controls, middle-click to close, and unsaved-change prompts
- **Accent color presets (`View → Accent`)** — switch between Mint, Amber, Ice Blue, Violet, Rose, and Monochrome (persisted in `slate_settings.txt` in portable mode)
- **Recent files (`File → Recent`)** — quick access to your last 10 opened or saved files (stored right alongside `slate.exe` in portable mode)
- **Open with Slate** — one-click toggle in `View → Open with Slate (Right-Click Menu)` to add/remove Slate from Windows Explorer's right-click menu (per-user, no admin required)
- **Drag & drop anywhere** — drop `.txt`, code files, or entire folders directly onto the window (even over the editor area) to open them in tabs; handles UTF-8, UTF-8 BOM, UTF-16 LE/BE, ANSI, and `LF` → `CRLF` normalization
- **Print (`File → Print...` / `Ctrl+P`)** — native Windows Print dialog with automatic word-wrapped pagination and printer-DPI typography
- **One-click Copy all** — hit **Copy all** in the top bar (or press `Ctrl+Shift+C`) to copy the entire active tab without losing your cursor or scroll position
- **Multi-format Save & Open** — defaults to Plain Text (`.txt`) with native file filters for `.md`, `.json`, `.yaml`, `.toml`, `.csv`, `.xml`, `.html`, `.css`, `.js`, `.ts`, `.rs`, `.py`, `.sql`, `.log`, `.ini`, scripts, and `*.*`
- **Native Windows 11 dark UI** — dark theme scrollbar (`DarkMode_Explorer`), dark popup menus, crisp vector caption buttons, Per-Monitor HiDPI scaling, and optional window transparency (`Alt+Down` / `Alt+Up`)

## Download

1. Grab `slate.exe` (standalone) or `Slate-Portable.zip` (portable folder) from the [Latest Release](https://github.com/Swibzy64/slate/releases/latest).
2. Double-click `slate.exe` to launch — no installer, no admin rights, and no registry writes.

Or download straight to your Desktop with PowerShell:

```powershell
irm https://github.com/Swibzy64/slate/releases/latest/download/slate.exe -OutFile "$env:USERPROFILE\Desktop\slate.exe"
```

## Shortcuts

<details>
<summary>Keyboard & mouse shortcuts</summary>

| Shortcut | Action |
| --- | --- |
| `Ctrl+T` / `Ctrl+N` | New tab |
| `Ctrl+W` / Middle-click tab | Close current tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / Previous tab |
| `Ctrl+O` (or Drag & Drop) | Open file(s) |
| `Ctrl+S` | Save |
| `Ctrl+Shift+S` | Save as... |
| `Ctrl+P` | Print... |
| `Ctrl+Shift+C` / **Copy all** button | Copy entire tab to clipboard |
| `Ctrl+A` | Select all |
| `Ctrl++` / `Ctrl+-` | Zoom text in / out |
| `Alt+Up` / `Alt+Down` | Increase / decrease window opacity |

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

- Windows 10 / 11 (x64)
- Rust (`stable` MSVC toolchain) + Windows SDK (`rc.exe`)

```powershell
git clone https://github.com/Swibzy64/slate.git
cd slate
cargo build --release
```

The release binary is output to `target\release\slate.exe`.

</details>

## How It Works

<details>
<summary>Architecture overview</summary>

- [src/main.rs](src/main.rs) — Win32 window loop, custom dark tab/menu/status bar rendering (double-buffered GDI with stack-allocated text buffers), subclassed `EDIT` controls for full-window drag-and-drop, O(1) caret `Ln / Col` via `EM_LINEFROMCHAR` / `EM_LINEINDEX`, and optional `WS_EX_LAYERED` opacity.
- [src/formats.rs](src/formats.rs) — UTF-16 file dialog filter table and status bar format labels.
- [build.rs](build.rs) — embeds [assets/slate.ico](assets/slate.ico) and Windows version metadata via `winresource`.

</details>

## Compatibility

| Requirement | Details |
| --- | --- |
| Operating System | Windows 10 / Windows 11 (x64) |
| Binary Size | ~155 KB standalone `.exe` (no external DLLs) |
| Memory | ~5 MB private RAM |
| Privileges | Standard user — no administrator rights required |
| Portability | 100% portable — zero installer or registry entries |

## Help

[Releases](https://github.com/Swibzy64/slate/releases) · [Report a bug](https://github.com/Swibzy64/slate/issues) · [How it works](#how-it-works) · [Contribute](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT License](LICENSE)
