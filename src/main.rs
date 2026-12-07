#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod formats;

#[cfg(windows)]
mod win32_app;

#[cfg(target_os = "linux")]
mod linux_app;

fn main() {
    #[cfg(windows)]
    win32_app::run();

    #[cfg(target_os = "linux")]
    linux_app::run();
}
