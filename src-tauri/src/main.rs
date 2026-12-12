// Prevents a console window from popping up behind the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    windows_island_custom_lib::run();
}
