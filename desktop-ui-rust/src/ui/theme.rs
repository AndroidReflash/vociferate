use eframe::egui::Color32;

use crate::constants::DARK_ACTIVE;
use crate::constants::DARK_BACKGROUND;
use crate::constants::DARK_ELEMENT;
use crate::constants::DARK_TEXT;
use crate::constants::LIGHT_ACTIVE;
use crate::constants::LIGHT_BACKGROUND;
use crate::constants::LIGHT_ELEMENT;
use crate::constants::LIGHT_TEXT;

pub fn background_color(light: bool) -> Color32 {
    if light { LIGHT_BACKGROUND } else { DARK_BACKGROUND }
}

pub fn text_color(light: bool) -> Color32 {
    if light { LIGHT_TEXT } else { DARK_TEXT }
}

pub fn element_color(light: bool) -> Color32 {
    if light { LIGHT_ELEMENT } else { DARK_ELEMENT }
}

pub fn active_color(light: bool) -> Color32 {
    if light { LIGHT_ACTIVE } else { DARK_ACTIVE }
}
