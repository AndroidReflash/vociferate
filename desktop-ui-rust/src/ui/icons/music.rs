use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Rect;

use crate::constants::MUSIC_OFF_TRIS;
use crate::constants::MUSIC_ON_TRIS;
use crate::ui::icons::mesh_paint::paint_icon_mesh;

pub fn music_on(painter: &Painter, rect: Rect, color: Color32) {
    paint_icon_mesh(painter, rect, MUSIC_ON_TRIS, color);
}

pub fn music_off(painter: &Painter, rect: Rect, color: Color32) {
    paint_icon_mesh(painter, rect, MUSIC_OFF_TRIS, color);
}
