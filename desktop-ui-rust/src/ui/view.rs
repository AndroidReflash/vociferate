use eframe::egui::Ui;

use crate::app::screen::Screen;
use crate::app::App;

use super::main_screen::main_screen;
use super::settings_screen::settings_screen;
use super::start_screen::start_screen;

pub fn view(app: &mut App, ui: &mut Ui) {
    match app.screen {
        Screen::Start => start_screen(app, ui),
        Screen::Main => main_screen(app, ui),
        Screen::Settings => settings_screen(app, ui),
    }
}
