use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Rect;

use crate::constants::MIC_OFF_TRIS;
use crate::constants::MIC_ON_TRIS;
use crate::ui::icons::mesh_paint::paint_icon_mesh;

pub fn mic_on(painter: &Painter, rect: Rect, color: Color32) {
    paint_icon_mesh(painter, rect, MIC_ON_TRIS, color);
}

pub fn mic_off(painter: &Painter, rect: Rect, color: Color32) {
    paint_icon_mesh(painter, rect, MIC_OFF_TRIS, color);
}
