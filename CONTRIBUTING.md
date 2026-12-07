# Contributing to Slate

Contributions, bug reports, and feature ideas are welcome.

## Development Setup

- **Windows**: Windows 10 or Windows 11 (x64), Rust (`stable` MSVC) + Windows SDK (`rc.exe` for embedding the app icon)
- **Linux**: x64 Linux with GTK3 development libraries (`sudo apt install libgtk-3-dev` on Ubuntu/Debian) + Rust (`stable`)

```sh
git clone https://github.com/Swibzy64/slate.git
cd slate
cargo build --release
```

## Guidelines

- Keep Slate **lightweight and dependency-minimal** (pure Win32 on Windows, direct GTK3 FFI on Linux—no heavy GUI frameworks or AI integrations).
- Verify `cargo build --release` compiles cleanly with zero warnings before opening a PR.
- Open an issue first if you want to discuss a larger UI or behavior change.
