use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Rect;

use crate::constants::SETTINGS_TRIS;
use crate::ui::icons::mesh_paint::paint_icon_mesh;

pub fn settings_icon(painter: &Painter, rect: Rect, color: Color32) {
    paint_icon_mesh(painter, rect, SETTINGS_TRIS, color);
}
