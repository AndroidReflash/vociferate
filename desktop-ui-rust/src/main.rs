#![windows_subsystem = "windows"]

mod app;
mod constants;
mod ui;

use eframe::Result;

fn main() -> Result {
    app::run()
}
