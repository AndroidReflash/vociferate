use eframe::egui::Align;
use eframe::egui::Color32;
use eframe::egui::FontId;
use eframe::egui::Frame;
use eframe::egui::Layout;
use eframe::egui::Rect;
use eframe::egui::RichText;
use eframe::egui::Sense;
use eframe::egui::Stroke;
use eframe::egui::TextEdit;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::pos2;

use crate::app::core::send;
use crate::app::App;
use crate::app::Message;
use crate::constants::BORDER_WIDTH;
use crate::constants::ERROR_COLOR;
use crate::constants::INPUT_BORDER_WIDTH;
use crate::constants::INPUT_BORDER_WIDTH_FOCUSED;
use crate::constants::INPUT_FIELD_PADDING;
use crate::constants::INPUT_INNER_HEIGHT;
use crate::constants::INPUT_LABEL_BG_PADDING;
use crate::constants::INPUT_LABEL_FLOATING_SIZE;
use crate::constants::INPUT_LABEL_INSET_X;
use crate::constants::INPUT_LABEL_RESTING_SIZE;
use crate::constants::INPUT_TEXT_HEIGHT;
use crate::constants::INPUT_TEXT_SIZE;
use crate::constants::SAVE_PADDING;
use crate::constants::SAVE_TEXT_SIZE;
use crate::constants::START_PADDING;
use crate::constants::START_SPACING;
use crate::constants::TEXT_ENTER_NAME;
use crate::constants::TEXT_NAME_LABEL;
use crate::constants::TEXT_NAME_PLACEHOLDER;
use crate::constants::TEXT_SAVE_CONTINUE;
use crate::constants::TEXT_SIZE_TITLE;
use crate::constants::TEXT_TITLE_APP;
use crate::ui::theme::active_color;
use crate::ui::theme::background_color;
use crate::ui::theme::element_color;
use crate::ui::theme::text_color;

pub fn start_screen(app: &mut App, ui: &mut Ui) {
    let element = element_color(app.light);
    let active = active_color(app.light);
    let text = text_color(app.light);
    let background = background_color(app.light);

    Frame::default().inner_margin(START_PADDING).show(ui, |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.y = START_SPACING;
            ui.set_width(ui.available_width());

            ui.label(
                RichText::new(TEXT_TITLE_APP)
                    .size(TEXT_SIZE_TITLE)
                    .color(text),
            );
            ui.label(RichText::new(TEXT_ENTER_NAME).color(text));

            name_field(app, ui, element, active, text, background);

            let clicked = save_button(ui, element, text);
            if clicked && !app.name_input.is_empty() {
                let name = app.name_input.clone();
                send(&app.tx, Message::DeviceNameSubmitted(name));
            }

            if let Some(error) = &app.start_error {
                ui.colored_label(ERROR_COLOR, error);
            }
        });
    });
}

fn name_field(
    app: &mut App,
    ui: &mut Ui,
    element: Color32,
    active: Color32,
    text: Color32,
    background: Color32,
) {
    let id = ui.make_persistent_id(TEXT_NAME_LABEL);
    let focused = ui.memory(|memory| memory.has_focus(id));
    let has_text = !app.name_input.is_empty();
    let floated = focused || has_text;
    let border = if focused { active } else { element };
    let border_width = if focused {
        INPUT_BORDER_WIDTH_FOCUSED
    } else {
        INPUT_BORDER_WIDTH
    };
    let typed = if focused { text } else { faded(text) };
    let hint = if focused && !has_text {
        TEXT_NAME_PLACEHOLDER
    } else {
        ""
    };

    let frame = Frame::default()
        .stroke(Stroke::new(border_width, border))
        .inner_margin(INPUT_FIELD_PADDING);
    let inner = frame.show(ui, |ui| {
        let width = ui.available_width();
        ui.allocate_ui_with_layout(
            Vec2::new(width, INPUT_INNER_HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                let edit = TextEdit::singleline(&mut app.name_input)
                    .id(id)
                    .frame(Frame::default())
                    .margin(0.0)
                    .font(FontId::proportional(INPUT_TEXT_SIZE))
                    .desired_width(f32::INFINITY)
                    .hint_text(hint)
                    .text_color(typed);
                let _ = ui.add_sized(
                    Vec2::new(ui.available_width(), INPUT_TEXT_HEIGHT),
                    edit,
                );
            },
        );
    });

    let rect = inner.response.rect;
    if floated {
        let label_color = if focused { active } else { element };
        paint_floating_label(
            ui,
            rect,
            TEXT_NAME_LABEL,
            label_color,
            background,
        );
    } else {
        paint_inside(
            ui,
            rect,
            TEXT_NAME_LABEL,
            INPUT_LABEL_RESTING_SIZE,
            element,
        );
    }
}

fn paint_floating_label(
    ui: &Ui,
    rect: Rect,
    label: &str,
    color: Color32,
    background: Color32,
) {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(INPUT_LABEL_FLOATING_SIZE),
        color,
    );
    let pos = pos2(
        rect.left() + INPUT_LABEL_INSET_X,
        rect.top() - galley.size().y * 0.5,
    );
    let bg = Rect::from_min_size(pos, galley.size())
        .expand(INPUT_LABEL_BG_PADDING);
    ui.painter().rect_filled(bg, 0.0_f32, background);
    ui.painter().galley(pos, galley, color);
}

fn paint_inside(ui: &Ui, rect: Rect, label: &str, size: f32, color: Color32) {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(size),
        color,
    );
    let pos = pos2(
        rect.left() + INPUT_LABEL_INSET_X,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(pos, galley, color);
}

fn faded(color: Color32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        color.a() / 2,
    )
}

fn save_button(ui: &mut Ui, element: Color32, text: Color32) -> bool {
    let frame = Frame::default()
        .stroke(Stroke::new(BORDER_WIDTH, element))
        .inner_margin(SAVE_PADDING);
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(TEXT_SAVE_CONTINUE)
                    .size(SAVE_TEXT_SIZE)
                    .color(text),
            );
        });
    });
    inner.response.interact(Sense::click()).clicked()
}
