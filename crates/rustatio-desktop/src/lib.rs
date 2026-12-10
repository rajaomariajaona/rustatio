mod app;
mod commands;
mod logging;
mod mcp;
mod persistence;
mod restore;
mod scheduler;
mod state;
mod tray;
mod watch;
#[cfg(test)]
mod watch_tests;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    app::run();
}
