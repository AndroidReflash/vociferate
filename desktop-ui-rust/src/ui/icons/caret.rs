use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Rect;

use crate::constants::KEYBOARD_ARROW_DOWN_TRIS;
use crate::constants::KEYBOARD_ARROW_UP_TRIS;
use crate::ui::icons::mesh_paint::paint_icon_mesh;

pub fn caret_up(painter: &Painter, rect: Rect, color: Color32) {
    paint_icon_mesh(painter, rect, KEYBOARD_ARROW_UP_TRIS, color);
}

pub fn caret_down(painter: &Painter, rect: Rect, color: Color32) {
    paint_icon_mesh(painter, rect, KEYBOARD_ARROW_DOWN_TRIS, color);
}
