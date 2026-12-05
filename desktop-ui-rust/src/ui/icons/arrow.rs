use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Rect;

use crate::constants::ARROW_BACK_TRIS;
use crate::ui::icons::mesh_paint::paint_icon_mesh;

pub fn arrow_back(painter: &Painter, rect: Rect, color: Color32) {
    paint_icon_mesh(painter, rect, ARROW_BACK_TRIS, color);
}
