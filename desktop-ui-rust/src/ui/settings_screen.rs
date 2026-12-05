use eframe::egui::Color32;
use eframe::egui::Frame;
use eframe::egui::RichText;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;

use crate::app::core::send;
use crate::app::App;
use crate::app::Message;
use crate::constants::SCREEN_PADDING;
use crate::constants::SMALL_PADDING;
use crate::constants::SPACING;
use crate::constants::TOP_SPACING;
use crate::constants::TEXT_DEVICES_INPUT;
use crate::constants::TEXT_DEVICES_OUTPUT;
use crate::constants::TEXT_DEVICE_DEFAULT;
use crate::constants::TEXT_INPUT_PREFIX;
use crate::constants::TEXT_OUTPUT_PREFIX;
use crate::ui::device_section::device_section;
use crate::ui::device_section::SectionKind;
use crate::ui::icon_button::icon_button;
use crate::ui::icons::arrow::arrow_back;
use crate::ui::theme::element_color;
use crate::ui::theme::text_color;

pub fn settings_screen(app: &mut App, ui: &mut Ui) {
    let element = element_color(app.light);
    let text = text_color(app.light);

    Frame::default().inner_margin(SCREEN_PADDING).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = SPACING;

        header(app, ui, element, text);

        let input_devices = app.input_devices.clone();
        let output_devices = app.output_devices.clone();
        let input_device = app.input_device.clone();
        let output_device = app.output_device.clone();
        let input_expanded = app.settings_input_expanded;
        let output_expanded = app.settings_output_expanded;

        ScrollArea::vertical().show(ui, |ui| {
            device_section(
                ui,
                app,
                SectionKind::Input,
                TEXT_DEVICES_INPUT,
                input_devices,
                input_device,
                input_expanded,
            );
            ui.separator();
            device_section(
                ui,
                app,
                SectionKind::Output,
                TEXT_DEVICES_OUTPUT,
                output_devices,
                output_device,
                output_expanded,
            );
        });
    });
}

fn header(app: &mut App, ui: &mut Ui, element: Color32, text: Color32) {
    Frame::default().inner_margin(SMALL_PADDING).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = TOP_SPACING;
            if icon_button(
                ui,
                arrow_back,
                element,
            )
                .clicked()
            {
                send(&app.tx, Message::CloseSettings);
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
    });
}
