use vociferate_core::uniffi_exports::PeerInfo;

use crate::app::core_command::CoreCommand;
use crate::app::handle_connection_event;
use crate::app::handle_discovery_event;
use crate::app::message::Message;
use crate::app::screen::Screen;
use crate::app::App;
use crate::constants::SERVER_PORT;
use crate::constants::TEXT_NAME_EMPTY;
use vociferate_core::uniffi_exports::AudioDevice;

pub fn update(app: &mut App, message: Message) {
    match message {
        Message::DeviceNameSubmitted(name) => {
            on_device_name_submitted(app, name);
        }
        Message::DeviceNameSaved(result) => on_device_name_saved(app, result),
        Message::DiscoveryEvent(event) => handle_discovery_event(app, event),
        Message::ConnectionEvent(event) => handle_connection_event(app, event),
        Message::DiscoveryStreamEnded(text) => on_stream_ended(app, text),
        Message::ConnectionStreamEnded(text) => on_stream_ended(app, text),
        Message::CoreError(text) => on_core_error(app, text),
        Message::CoreFlowsFinished(result) => {
            on_core_flows_finished(app, result);
        }
        Message::OpenSettings => on_open_settings(app),
        Message::CloseSettings => app.screen = Screen::Main,
        Message::ToggleSettingsInput => {
            app.settings_input_expanded = !app.settings_input_expanded;
        }
        Message::ToggleSettingsOutput => {
            app.settings_output_expanded = !app.settings_output_expanded;
        }
        Message::InputDevicesLoaded(devices) => app.input_devices = devices,
        Message::OutputDevicesLoaded(devices) => app.output_devices = devices,
        Message::ToggleListening => on_toggle_listening(app),
        Message::ToggleSpeakers => on_toggle_speakers(app),
        Message::ListeningSet(value) => on_listening_set(app, value),
        Message::SpeakersSet(value) => on_speakers_set(app, value),
        Message::ToggleTheme => on_toggle_theme(app),
        Message::ThemePersisted(result) => on_theme_persisted(app, result),
        Message::SetInputDevice(device) => on_set_input_device(app, device),
        Message::SetOutputDevice(device) => on_set_output_device(app, device),
        Message::SetInputDefault => on_set_input_default(app),
        Message::SetOutputDefault => on_set_output_default(app),
        Message::InputDevicePersisted(result) => on_persisted(app, result),
        Message::OutputDevicePersisted(result) => on_persisted(app, result),
        Message::ConnectToPeer(id) => on_connect_to_peer(app, id),
        Message::DisconnectPeer(id) => on_disconnect_peer(app, id),
        Message::PeerActionFinished(result) => {
            on_peer_action_finished(app, result);
        }
    }
}

fn on_device_name_submitted(app: &mut App, name: String) {
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        app.start_error = Some(TEXT_NAME_EMPTY.to_string());
        return;
    }
    app.device_name = trimmed.clone();
    app.start_error = None;
    app.core.send(CoreCommand::SaveDeviceName(trimmed));
}

fn on_device_name_saved(app: &mut App, result: Result<(), String>) {
    match result {
        Ok(()) => {
            app.screen = Screen::Main;
            app.error_message = None;
            app.core.send(CoreCommand::StartCoreFlows);
        }
        Err(text) => {
            app.start_error = Some(text.clone());
            app.error_message = Some(text);
        }
    }
}

fn on_stream_ended(app: &mut App, text: String) {
    eprintln!("{text}");
    app.error_message = Some(text);
}

fn on_core_error(app: &mut App, text: String) {
    eprintln!("{text}");
    app.error_message = Some(text);
}

fn on_core_flows_finished(app: &mut App, result: Result<(), String>) {
    if let Err(text) = result {
        on_core_error(app, text);
    }
}

fn on_open_settings(app: &mut App) {
    app.screen = Screen::Settings;
    app.settings_input_expanded = false;
    app.settings_output_expanded = false;
    app.core.send(CoreCommand::LoadInputDevices);
    app.core.send(CoreCommand::LoadOutputDevices);
}

fn on_toggle_listening(app: &mut App) {
    app.core.send(CoreCommand::ToggleListening {
        listening: app.listening,
        input: app.input_device.clone(),
    });
}

fn on_toggle_speakers(app: &mut App) {
    app.core.send(CoreCommand::ToggleSpeakers {
        speakers: app.speakers,
        output: app.output_device.clone(),
    });
}

fn on_toggle_theme(app: &mut App) {
    app.light = !app.light;
    app.core.send(CoreCommand::ToggleTheme(app.light));
}

fn on_theme_persisted(app: &mut App, result: Result<(), String>) {
    if let Err(text) = result {
        on_core_error(app, text);
    }
}

fn on_set_input_device(app: &mut App, device: AudioDevice) {
    app.input_device = Some(device.id.clone());
    app.core.send(CoreCommand::SetInputDevice(device.id));
}

fn on_set_output_device(app: &mut App, device: AudioDevice) {
    app.output_device = Some(device.id.clone());
    app.core.send(CoreCommand::SetOutputDevice(device.id));
}

fn on_set_input_default(app: &mut App) {
    app.input_device = None;
    app.core.send(CoreCommand::SetInputDefault);
}

fn on_set_output_default(app: &mut App) {
    app.output_device = None;
    app.core.send(CoreCommand::SetOutputDefault);
}

fn on_persisted(app: &mut App, result: Result<(), String>) {
    match result {
        Ok(()) => app.error_message = None,
        Err(text) => on_core_error(app, text),
    }
}

fn on_listening_set(app: &mut App, value: bool) {
    app.listening = value;
    if value {
        app.error_message = None;
    }
}

fn on_speakers_set(app: &mut App, value: bool) {
    app.speakers = value;
    if value {
        app.error_message = None;
    }
}

fn on_connect_to_peer(app: &mut App, id: String) {
    let Some(device) = app.devices.iter().find(|d| d.id == id) else {
        on_core_error(app, format!("устройство {id} не найдено"));
        return;
    };
    let peer = PeerInfo {
        id: device.id.clone(),
        name: device.id.clone(),
        ip: device.address.clone(),
        port: SERVER_PORT,
        hostname: device.name.clone(),
        is_active_micro: device.saying_something,
    };
    app.core.send(CoreCommand::ConnectPeer(peer));
}

fn on_disconnect_peer(app: &mut App, id: String) {
    app.core.send(CoreCommand::DisconnectPeer(id));
}

fn on_peer_action_finished(app: &mut App, result: Result<(), String>) {
    if let Err(text) = result {
        on_core_error(app, text);
    }
}
