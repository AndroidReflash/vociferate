use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Rect;
use eframe::egui::vec2;

use crate::constants::ICON_HALF_FACTOR;
use crate::constants::MOON_BITE_OFFSET_X;
use crate::constants::MOON_BITE_OFFSET_Y;
use crate::constants::MOON_BITE_SCALE;

pub fn moon(painter: &Painter, rect: Rect, color: Color32, cut: Color32) {
    let center = rect.center();
    let radius = rect.width() * ICON_HALF_FACTOR;
    let bite_offset =
        vec2(radius * MOON_BITE_OFFSET_X, -radius * MOON_BITE_OFFSET_Y);

    painter.circle_filled(center, radius, color);
    painter.circle_filled(center + bite_offset, radius * MOON_BITE_SCALE, cut);
}
