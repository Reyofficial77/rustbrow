#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod favicon;
mod store;
mod tabs;
mod ui;
#[cfg(windows)]
mod windows_app;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod desktop_app;

fn main() {
    if std::env::args().any(|arg| arg == "--version") {
        println!("RustBrow {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    #[cfg(windows)]
    windows_app::main();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    desktop_app::main();
}
