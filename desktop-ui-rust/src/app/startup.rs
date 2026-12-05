use std::any::Any;
use std::cell::Cell;
use std::fs::create_dir_all;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Duration;

use eframe::egui::CentralPanel;
use eframe::egui::Color32;
use eframe::egui::Context;
use eframe::egui::Frame;
use eframe::egui::IconData;
use eframe::egui::Ui;
use eframe::egui::ViewportBuilder;
use eframe::egui::Visuals;
use eframe::App;
use eframe::AppCreator;
use eframe::Error;
use eframe::Frame as EframeFrame;
use eframe::NativeOptions;
use eframe::Renderer;
use eframe::Result;
use eframe::WgpuConfiguration;
use eframe::icon_data::from_png_bytes;
use eframe::egui_wgpu::WgpuSetup;
use eframe::egui_wgpu::WgpuSetupCreateNew;
use eframe::run_native;
use eframe::wgpu::Adapter;
use eframe::wgpu::DeviceType;
use eframe::wgpu::Surface;
use vociferate_core::uniffi_exports::get_bool_setting;
use vociferate_core::uniffi_exports::get_device_name;
use vociferate_core::uniffi_exports::init_database;

use crate::app::core;
use crate::app::core::Core;
use crate::app::core_command::CoreCommand;
use crate::app::screen::Screen;
use crate::app::update::update;
use crate::app::App as VociferateApp;
use crate::app::Message;
use crate::constants::APP_TITLE;
use crate::constants::COLOR_MAX;
use crate::constants::DB_DIR;
use crate::constants::DB_FILE;
use crate::constants::REPAINT_MS;
use crate::constants::SETTING_KEY_INPUT_DEVICE;
use crate::constants::SETTING_KEY_OUTPUT_DEVICE;
use crate::constants::SETTING_KEY_THEME;
use crate::constants::WINDOW_HEIGHT;
use crate::constants::WINDOW_WIDTH;
use crate::ui::theme::background_color;
use crate::ui::theme::text_color;
use crate::ui::view::view;

pub fn run() -> Result {
    prepare_database()?;
    run_with_fallback()
}

fn run_with_fallback() -> Result {
    let app_created = Cell::new(false);

    let glow_error = match run_attempt(Renderer::Glow, &app_created) {
        Ok(()) => return Ok(()),
        Err(error) => error,
    };

    if app_created.get() {
        return Err(glow_error);
    }

    eprintln!(
        "egui-glow не запустился: {glow_error}; \
         переключение на egui-wgpu с CPU-рендерингом"
    );

    run_attempt(Renderer::Wgpu, &app_created)
}

fn run_attempt(renderer: Renderer, app_created: &Cell<bool>) -> Result {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        run_native(
            APP_TITLE,
            native_options(renderer),
            app_creator(app_created),
        )
    }));

    match outcome {
        Ok(result) => result,
        Err(panic) => Err(Error::AppCreation(
            panic_message(panic).into(),
        )),
    }
}

fn app_creator<'app>(app_created: &'app Cell<bool>) -> AppCreator<'app> {
    Box::new(move |_cc| {
        app_created.set(true);
        Ok(Box::new(StudioApp { app: build_app() }) as Box<dyn App>)
    })
}

fn native_options(renderer: Renderer) -> NativeOptions {
    let viewport = ViewportBuilder::default()
        .with_title(APP_TITLE)
        .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
        .with_icon(window_icon());

    let mut options = NativeOptions {
        viewport,
        renderer,
        ..Default::default()
    };

    if renderer == Renderer::Wgpu {
        options.wgpu_options = cpu_wgpu_configuration();
    }

    options
}

fn window_icon() -> IconData {
    let png = include_bytes!(
        "../../../composeApp/src/jvmMain/resources/icon_vociferate.png"
    );

    from_png_bytes(png).expect("иконка окна: невалидный PNG")
}

fn cpu_wgpu_configuration() -> WgpuConfiguration {
    let mut create_new = WgpuSetupCreateNew::without_display_handle();
    create_new.native_adapter_selector = Some(Arc::new(select_cpu_adapter));

    WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(create_new),
        ..Default::default()
    }
}

fn select_cpu_adapter(
    adapters: &[Adapter],
    surface: Option<&Surface<'_>>,
) -> Result<Adapter, String> {
    adapters
        .iter()
        .find(|adapter| is_cpu_adapter(*adapter, surface))
        .cloned()
        .ok_or_else(|| "нет CPU wgpu-адаптера".to_string())
}

fn is_cpu_adapter(adapter: &Adapter, surface: Option<&Surface<'_>>) -> bool {
    adapter.get_info().device_type == DeviceType::Cpu
        && surface.map_or(true, |s| adapter.is_surface_supported(s))
}

fn panic_message(panic: Box<dyn Any + Send>) -> String {
    if let Some(message) = panic.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = panic.downcast_ref::<String>() {
        message.clone()
    } else {
        "рендер завершился паникой".to_string()
    }
}

fn build_app() -> VociferateApp {
    let (tx, rx) = channel::<Message>();

    let device_name = read_device_name();
    let screen = match &device_name {
        Some(_) => Screen::Main,
        None => Screen::Start,
    };
    let light = read_light_theme();
    let device_name = device_name.unwrap_or_default();

    let starts_main = matches!(screen, Screen::Main);
    let app = VociferateApp {
        screen,
        device_name,
        name_input: String::new(),
        start_error: None,
        devices: Vec::new(),
        error_message: None,
        listening: false,
        speakers: false,
        input_device: read_input_device(),
        output_device: read_output_device(),
        input_devices: Vec::new(),
        output_devices: Vec::new(),
        settings_input_expanded: false,
        settings_output_expanded: false,
        light,
        tx: tx.clone(),
        rx,
        core: Core::start(tx.clone()),
    };

    if starts_main {
        app.core.send(CoreCommand::StartCoreFlows);
    }

    app
}

fn prepare_database() -> Result {
    create_dir_all(DB_DIR)
        .map_err(|e| Error::AppCreation(format!("каталог БД: {e}").into()))?;
    init_database(DB_FILE.to_string())
        .map_err(|e| Error::AppCreation(format!("init_database: {e}").into()))?;
    Ok(())
}

fn read_device_name() -> Option<String> {
    match get_device_name() {
        Ok(name) => name,
        Err(error) => {
            eprintln!("get_device_name: {error}");
            None
        }
    }
}

fn read_input_device() -> Option<String> {
    core::read_string_setting(SETTING_KEY_INPUT_DEVICE)
}

fn read_output_device() -> Option<String> {
    core::read_string_setting(SETTING_KEY_OUTPUT_DEVICE)
}

fn read_light_theme() -> bool {
    match get_bool_setting(SETTING_KEY_THEME.to_string()) {
        Ok(value) => value.unwrap_or(true),
        Err(error) => {
            eprintln!("чтение темы: {error}");
            true
        }
    }
}

struct StudioApp {
    app: VociferateApp,
}

impl App for StudioApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut EframeFrame) {
        let ctx = ui.ctx().clone();
        apply_visuals(&ctx, self.app.light);

        while let Ok(message) = self.app.rx.try_recv() {
            update(&mut self.app, message);
        }

        let background = background_color(self.app.light);
        CentralPanel::default()
            .frame(Frame::default().fill(background))
            .show(ui, |ui| view(&mut self.app, ui));

        ctx.request_repaint_after(Duration::from_millis(REPAINT_MS));
    }

    fn clear_color(&self, _visuals: &Visuals) -> [f32; 4] {
        clear_color_array(background_color(self.app.light))
    }
}

fn apply_visuals(ctx: &Context, light: bool) {
    let mut visuals = if light { Visuals::light() } else { Visuals::dark() };
    visuals.panel_fill = background_color(light);
    visuals.window_fill = background_color(light);
    visuals.override_text_color = Some(text_color(light));
    ctx.set_visuals(visuals);
}

fn clear_color_array(color: Color32) -> [f32; 4] {
    let [r, g, b, a] = color.to_array();
    [
        f32::from(r) / COLOR_MAX,
        f32::from(g) / COLOR_MAX,
        f32::from(b) / COLOR_MAX,
        f32::from(a) / COLOR_MAX,
    ]
}
