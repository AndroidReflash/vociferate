use eframe::egui::Color32;
use eframe::egui::Context;
use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use eframe::egui::pos2;

use crate::constants::FULL_CYCLE;
use crate::constants::ICON_ONE;
use crate::constants::MIN_ALPHA;
use crate::constants::TALKING_ARC_SEGMENTS;
use crate::constants::TALKING_ARC_SWEEP_DEG;
use crate::constants::TALKING_HEAD_OFFSET;
use crate::constants::TALKING_HEAD_RADIUS;
use crate::constants::TALKING_LEFT_START_DEG;
use crate::constants::TALKING_MAX_RADIUS;
use crate::constants::TALKING_MIN_RADIUS;
use crate::constants::TALKING_PERIOD_SECS;
use crate::constants::TALKING_RIGHT_START_DEG;
use crate::constants::TALKING_STROKE_WIDTH;

pub fn talking_icon(
    ctx: &Context,
    painter: &Painter,
    rect: Rect,
    color: Color32,
) {
    let time = ctx.input(|i| i.time);
    let phase = ((time / TALKING_PERIOD_SECS) % FULL_CYCLE) as f32;
    let wave_radius =
        TALKING_MIN_RADIUS + phase * (TALKING_MAX_RADIUS - TALKING_MIN_RADIUS);
    let alpha = (ICON_ONE - phase).clamp(MIN_ALPHA, ICON_ONE);
    let wave_color = color.gamma_multiply(alpha);

    let center = rect.center();
    let head_center = pos2(center.x, center.y - TALKING_HEAD_OFFSET);
    let stroke = Stroke::new(TALKING_STROKE_WIDTH, wave_color);

    painter.circle_filled(head_center, TALKING_HEAD_RADIUS, color);
    painter.add(arc(head_center, wave_radius, TALKING_LEFT_START_DEG, stroke));
    painter.add(arc(head_center, wave_radius, TALKING_RIGHT_START_DEG, stroke));

    ctx.request_repaint();
}

fn arc(center: Pos2, radius: f32, start_deg: f32, stroke: Stroke) -> Shape {
    let mut points = Vec::new();
    for i in 0..=TALKING_ARC_SEGMENTS {
        let frac = i as f32 / TALKING_ARC_SEGMENTS as f32;
        let deg = start_deg + frac * TALKING_ARC_SWEEP_DEG;
        let rad = deg.to_radians();
        points.push(pos2(
            center.x + radius * rad.cos(),
            center.y + radius * rad.sin(),
        ));
    }
    Shape::line(points, stroke)
}

