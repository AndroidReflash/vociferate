use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::Vec2;

use crate::constants::BUTTON_ICON_PADDING;
use crate::constants::BUTTON_SIZE;

pub fn icon_button(
    ui: &mut Ui,
    draw: impl FnOnce(&Painter, Rect, Color32),
    color: Color32,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::splat(BUTTON_SIZE), Sense::click());
    let inner = rect.shrink(BUTTON_ICON_PADDING);
    draw(ui.painter(), inner, color);
    response
}

