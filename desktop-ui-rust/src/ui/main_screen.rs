use eframe::egui::Align;
use eframe::egui::Color32;
use eframe::egui::Frame;
use eframe::egui::Label;
use eframe::egui::Layout;
use eframe::egui::RichText;
use eframe::egui::ScrollArea;
use eframe::egui::Sense;
use eframe::egui::Stroke;
use eframe::egui::Ui;
use eframe::egui::Vec2;

use crate::app::core::send;
use crate::app::discovered_device::DiscoveredDevice;
use crate::app::App;
use crate::app::Message;
use crate::constants::BORDER_WIDTH;
use crate::constants::BOTTOM_BAR_HEIGHT;
use crate::constants::BOTTOM_BUTTONS;
use crate::constants::BUTTON_SIZE;
use crate::constants::CONTACT_ADDRESS_SIZE;
use crate::constants::CONTACT_NAME_SIZE;
use crate::constants::DIVIDER_HEIGHT;
use crate::constants::DIVIDER_PADDING;
use crate::constants::MIN_LIST;
use crate::constants::SPACING_FACTOR;
use crate::constants::DEVICE_LIST_SPACING;
use crate::constants::ERROR_COLOR;
use crate::constants::ROW_PADDING;
use crate::constants::ROW_SPACING;
use crate::constants::SCREEN_PADDING;
use crate::constants::SPACING;
use crate::constants::TALKING_ICON_SIZE;
use crate::constants::TEXT_DEVICE_DEFAULT;
use crate::constants::TEXT_INPUT_PREFIX;
use crate::constants::TEXT_NOTHING_FOUND;
use crate::constants::TEXT_NO_NAME;
use crate::constants::TEXT_OUTPUT_PREFIX;
use crate::constants::TEXT_SIZE_NAME;
use crate::constants::TOP_SPACING;
use crate::ui::icon_button::icon_button;
use crate::ui::icons::mic::mic_off;
use crate::ui::icons::mic::mic_on;
use crate::ui::icons::moon::moon;
use crate::ui::icons::music::music_off;
use crate::ui::icons::music::music_on;
use crate::ui::icons::settings::settings_icon;
use crate::ui::icons::talking::talking_icon;
use crate::ui::theme::active_color;
use crate::ui::theme::background_color;
use crate::ui::theme::element_color;
use crate::ui::theme::text_color;

pub fn main_screen(app: &mut App, ui: &mut Ui) {
    let element = element_color(app.light);
    let active = active_color(app.light);
    let text = text_color(app.light);
    let background = background_color(app.light);

    Frame::default()
        .inner_margin(SCREEN_PADDING)
        .fill(background)
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.set_width(width);
            ui.set_min_height(ui.available_height());
            ui.spacing_mut().item_spacing.y = SPACING;
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                top_bar(app, ui, element, text);

                if let Some(error) = &app.error_message {
                    ui.vertical_centered(|ui| {
                        ui.colored_label(ERROR_COLOR, error);
                    });
                }

                device_list(app, ui, width, element, active, text);

                divider(ui, width, element);

                bottom_bar(app, ui, width, element, active);
                ui.vertical_centered(|ui| {
                    device_name_label(app, ui, active);
                });
            });
        });
}

fn top_bar(app: &mut App, ui: &mut Ui, element: Color32, text: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = TOP_SPACING;
        let background = background_color(app.light);
        if icon_button(ui, |p, r, c| moon(p, r, c, background), element)
            .clicked()
        {
            send(&app.tx, Message::ToggleTheme);
        }
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            let input = app
                .input_device
                .clone()
                .unwrap_or_else(|| TEXT_DEVICE_DEFAULT.to_string());
            let output = app
                .output_device
                .clone()
                .unwrap_or_else(|| TEXT_DEVICE_DEFAULT.to_string());
            let in_line = format!("{TEXT_INPUT_PREFIX}{input}");
            let out_line = format!("{TEXT_OUTPUT_PREFIX}{output}");
            ui.label(RichText::new(in_line).color(text));
            ui.label(RichText::new(out_line).color(text));
        });
    });
}

fn device_list(
    app: &mut App,
    ui: &mut Ui,
    width: f32,
    element: Color32,
    active: Color32,
    text: Color32,
) {
    let devices = app.devices.clone();
    let list_height = (ui.available_height() - bottom_reserve()).max(MIN_LIST);
    ui.allocate_ui_with_layout(
        Vec2::new(width, list_height),
        Layout::top_down(Align::Center),
        |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(list_height)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if devices.is_empty() {
                        let label =
                            RichText::new(TEXT_NOTHING_FOUND).color(text);
                        ui.vertical_centered(|ui| {
                            ui.label(label);
                        });
                        return;
                    }
                    for (index, device) in devices.iter().enumerate() {
                        if index > 0 {
                            ui.add_space(DEVICE_LIST_SPACING);
                        }
                        device_row(app, ui, device, element, active, text);
                    }
                });
        },
    );
}

fn divider(ui: &mut Ui, width: f32, element: Color32) {
    ui.add_space(DIVIDER_PADDING);
    let size = Vec2::new(width, DIVIDER_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, DIVIDER_HEIGHT, element);
    ui.add_space(DIVIDER_PADDING);
}

fn bottom_bar(
    app: &mut App,
    ui: &mut Ui,
    width: f32,
    element: Color32,
    active: Color32,
) {
    let gap = space_between_gap(width);
    ui.allocate_ui_with_layout(
        Vec2::new(width, BUTTON_SIZE),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            let mic_color = if app.listening { active } else { element };
            let mic = if app.listening { mic_on } else { mic_off };
            let mic_response =
                icon_button(ui, |p, r, c| mic(p, r, c), mic_color);
            if mic_response.clicked() {
                send(&app.tx, Message::ToggleListening);
            }

            ui.add_space(gap);

            let speaker_color =
                if app.speakers { active } else { element };
            let speaker = if app.speakers { music_on } else { music_off };
            let speaker_response =
                icon_button(ui, |p, r, c| speaker(p, r, c), speaker_color);
            if speaker_response.clicked() {
                send(&app.tx, Message::ToggleSpeakers);
            }

            ui.add_space(gap);

            let settings_response =
                icon_button(ui, |p, r, c| settings_icon(p, r, c), element);
            if settings_response.clicked() {
                send(&app.tx, Message::OpenSettings);
            }
        },
    );
}

fn space_between_gap(width: f32) -> f32 {
    let occupied = BUTTON_SIZE * BOTTOM_BUTTONS;
    let gaps = BOTTOM_BUTTONS - 1.0;
    ((width - occupied) / gaps).max(MIN_LIST)
}

fn device_name_label(app: &App, ui: &mut Ui, active: Color32) {
    let name = if app.device_name.is_empty() {
        TEXT_NO_NAME
    } else {
        app.device_name.as_str()
    };
    ui.label(RichText::new(name).size(TEXT_SIZE_NAME).color(active));
}

fn device_row(
    app: &mut App,
    ui: &mut Ui,
    device: &DiscoveredDevice,
    element: Color32,
    active: Color32,
    text: Color32,
) {
    let stroke_color = if device.is_selected { active } else { element };
    let frame = Frame::default()
        .stroke(Stroke::new(BORDER_WIDTH, stroke_color));
    let inner = frame.show(ui, |ui| {
        let width = ui.available_width();
        let row_size = Vec2::new(width, TALKING_ICON_SIZE);
        ui.allocate_ui_with_layout(
            row_size,
            Layout::left_to_right(Align::Center),
            |ui| {
                Frame::default()
                    .inner_margin(ROW_PADDING)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = ROW_SPACING;
                            let name_label = Label::new(
                                RichText::new(&device.name)
                                    .size(CONTACT_NAME_SIZE)
                                    .color(text),
                            )
                            .truncate();
                            ui.add(name_label);
                            let address =
                                format!("{}:{}", device.address, device.port);
                            let addr_label = Label::new(
                                RichText::new(address)
                                    .size(CONTACT_ADDRESS_SIZE)
                                    .color(text),
                            )
                            .truncate();
                            ui.add(addr_label);
                        });
                    });
                ui.with_layout(
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        if device.saying_something {
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::splat(TALKING_ICON_SIZE),
                                Sense::hover(),
                            );
                            let ctx = ui.ctx().clone();
                            talking_icon(
                                &ctx,
                                ui.painter(),
                                rect,
                                active,
                            );
                        }
                    },
                );
            },
        );
    });

    if inner.response.interact(Sense::click()).clicked() {
        if device.is_selected {
            send(&app.tx, Message::DisconnectPeer(device.id.clone()));
        } else {
            send(&app.tx, Message::ConnectToPeer(device.id.clone()));
        }
    }
}

fn bottom_reserve() -> f32 {
    BOTTOM_BAR_HEIGHT
        + DIVIDER_HEIGHT
        + TEXT_SIZE_NAME
        + SPACING * SPACING_FACTOR
}
