# Slate

An ultra-lightweight, fast, dark-mode tabbed notepad for Windows built in pure Win32 Rust (`windows-sys`) with zero AI and zero GUI framework bloat.

## Highlights
- **Tiny footprint**: ~149 KB release binary, ~5 MB private RAM
- **Tabbed editing**: Create, switch, and close tabs with unsaved-change protection
- **Multi-format Save / Open**: Defaults to `.txt` with native file filters for `.md`, `.json`, `.yaml`, `.toml`, `.csv`, `.xml`, `.html`, `.css`, `.js`, `.ts`, `.rs`, `.py`, `.sql`, `.log`, `.ini`, shell scripts, and `*.*`
- **Native Windows 11 dark UI**: Dark scrollbar, dark menus, crisp vector caption buttons, HiDPI support, and optional transparency (`Alt+Up` / `Alt+Down`)

## Shortcuts
- `Ctrl+T` / `Ctrl+N` — New tab
- `Ctrl+W` — Close current tab (or middle-click tab)
- `Ctrl+Tab` / `Ctrl+Shift+Tab` — Switch tabs
- `Ctrl+O` — Open file
- `Ctrl+S` / `Ctrl+Shift+S` — Save / Save As
- `Ctrl+A` — Select all
- `Ctrl++` / `Ctrl+-` — Zoom text size
- `Alt+Up` / `Alt+Down` — Adjust window opacity

## Build
```powershell
cargo build --release
```
The compiled binary is written to `target\release\slate.exe`.
