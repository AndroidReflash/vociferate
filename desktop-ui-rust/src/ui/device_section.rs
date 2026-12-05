use eframe::egui::Align;
use eframe::egui::Color32;
use eframe::egui::Layout;
use eframe::egui::Frame;
use eframe::egui::Margin;
use eframe::egui::Label;
use eframe::egui::RichText;
use eframe::egui::ScrollArea;
use eframe::egui::Sense;
use eframe::egui::Stroke;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use vociferate_core::uniffi_exports::AudioDevice;

use crate::app::core::send;
use crate::app::App;
use crate::app::Message;
use crate::constants::BORDER_WIDTH;
use crate::constants::ICON_SIZE;
use crate::constants::ROW_PADDING;
use crate::constants::SCROLL_MAX_HEIGHT;
use crate::constants::SECTION_BOTTOM_PADDING;
use crate::constants::SECTION_HEADER_HEIGHT;
use crate::constants::SECTION_TEXT_SIZE;
use crate::constants::SMALL_PADDING;
use crate::constants::TEXT_DEFAULT;
use crate::constants::TEXT_NO_DEVICES;
use crate::constants::TRANSPARENT;
use crate::ui::icons::caret::caret_down;
use crate::ui::icons::caret::caret_up;
use crate::ui::theme::element_color;
use crate::ui::theme::text_color;

pub enum SectionKind {
    Input,
    Output,
}

pub fn device_section(
    ui: &mut Ui,
    app: &mut App,
    kind: SectionKind,
    title: &str,
    devices: Vec<AudioDevice>,
    selected: Option<String>,
    expanded: bool,
) {
    let element = element_color(app.light);
    let text = text_color(app.light);

    let header = Frame::default()
        .stroke(Stroke::new(BORDER_WIDTH, element))
        .inner_margin(Margin {
            bottom: SECTION_BOTTOM_PADDING,
            ..Margin::ZERO
        })
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.allocate_ui_with_layout(
                Vec2::new(width, SECTION_HEADER_HEIGHT),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_space(SMALL_PADDING);
                    ui.add(
                        Label::new(
                            RichText::new(title)
                                .size(SECTION_TEXT_SIZE)
                                .color(text),
                        )
                        .truncate(),
                    );
                    ui.with_layout(
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            ui.add_space(SMALL_PADDING);
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::splat(ICON_SIZE),
                                Sense::hover(),
                            );
                            if expanded {
                                caret_down(ui.painter(), rect, element);
                            } else {
                                caret_up(ui.painter(), rect, element);
                            }
                        },
                    );
                },
            );
        });

    if header.response.interact(Sense::click()).clicked() {
        match &kind {
            SectionKind::Input => send(&app.tx, Message::ToggleSettingsInput),
            SectionKind::Output => send(&app.tx, Message::ToggleSettingsOutput),
        }
    }

    if !expanded {
        return;
    }

    if devices.is_empty() {
        ui.label(RichText::new(TEXT_NO_DEVICES).color(text));
        return;
    }

    ScrollArea::vertical().max_height(SCROLL_MAX_HEIGHT).show(ui, |ui| {
        default_row(app, ui, &kind, selected.is_none(), element, text);
        for device in &devices {
            device_item_row(app, ui, &kind, device, &selected, element, text);
        }
    });
}

fn default_row(
    app: &mut App,
    ui: &mut Ui,
    kind: &SectionKind,
    selected: bool,
    element: Color32,
    text: Color32,
) {
    let color = if selected { element } else { TRANSPARENT };
    let frame = Frame::default()
        .stroke(Stroke::new(BORDER_WIDTH, color))
        .inner_margin(ROW_PADDING);
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(TEXT_DEFAULT).color(text));
        });
    });
    if inner.response.interact(Sense::click()).clicked() {
        match kind {
            SectionKind::Input => send(&app.tx, Message::SetInputDefault),
            SectionKind::Output => send(&app.tx, Message::SetOutputDefault),
        }
    }
}

fn device_item_row(
    app: &mut App,
    ui: &mut Ui,
    kind: &SectionKind,
    device: &AudioDevice,
    selected: &Option<String>,
    element: Color32,
    text: Color32,
) {
    let is_selected = selected.as_deref() == Some(device.id.as_str());
    let color = if is_selected { element } else { TRANSPARENT };
    let frame = Frame::default()
        .stroke(Stroke::new(BORDER_WIDTH, color))
        .inner_margin(ROW_PADDING);
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            let label =
                Label::new(RichText::new(&device.name).color(text));
            ui.add(label.truncate());
        });
    });
    if inner.response.interact(Sense::click()).clicked() {
        match kind {
            SectionKind::Input => {
                send(&app.tx, Message::SetInputDevice(device.clone()));
            }
            SectionKind::Output => {
                send(&app.tx, Message::SetOutputDevice(device.clone()));
            }
        }
    }
}
