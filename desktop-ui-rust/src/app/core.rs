use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::sync::mpsc::channel;
use std::thread::spawn;

use vociferate_core::uniffi_exports::AudioConfig;
use vociferate_core::uniffi_exports::PeerInfo;
use vociferate_core::uniffi_exports::RUNTIME;
use vociferate_core::uniffi_exports::VoiceError;
use vociferate_core::uniffi_exports::connect_to_peer;
use vociferate_core::uniffi_exports::delete_setting;
use vociferate_core::uniffi_exports::disconnect_peer;
use vociferate_core::uniffi_exports::get_bool_setting;
use vociferate_core::uniffi_exports::get_string_setting;
use vociferate_core::uniffi_exports::list_audio_input_devices;
use vociferate_core::uniffi_exports::list_audio_output_devices;
use vociferate_core::uniffi_exports::next_connection_event;
use vociferate_core::uniffi_exports::next_discovery_event;
use vociferate_core::uniffi_exports::set_bool_setting;
use vociferate_core::uniffi_exports::set_device_name;
use vociferate_core::uniffi_exports::set_string_setting;
use vociferate_core::uniffi_exports::start_discovery;
use vociferate_core::uniffi_exports::start_listening_micro;
use vociferate_core::uniffi_exports::start_server;
use vociferate_core::uniffi_exports::start_speakers;
use vociferate_core::uniffi_exports::stop_listening_micro;
use vociferate_core::uniffi_exports::stop_speakers;

use crate::app::Message;
use crate::app::core_command::CoreCommand;
use crate::constants::AUDIO_BUFFER_SIZE;
use crate::constants::AUDIO_CHANNELS;
use crate::constants::AUDIO_SAMPLE_RATE;
use crate::constants::SERVER_BIND_ADDR;
use crate::constants::SERVER_PORT;
use crate::constants::SETTING_KEY_INPUT_DEVICE;
use crate::constants::SETTING_KEY_INPUT_LISTEN;
use crate::constants::SETTING_KEY_OUTPUT_DEVICE;
use crate::constants::SETTING_KEY_OUTPUT_LISTEN;
use crate::constants::SETTING_KEY_THEME;

pub struct Core {
    cmd_tx: Sender<CoreCommand>,
}

pub fn send(tx: &Sender<Message>, message: Message) {
    if let Err(error) = tx.send(message) {
        eprintln!("не удалось доставить сообщение UI: {error}");
    }
}

impl Core {
    pub fn start(tx: Sender<Message>) -> Self {
        let (cmd_tx, cmd_rx) = channel::<CoreCommand>();

        spawn_discovery_consumer(tx.clone());
        spawn_connection_consumer(tx.clone());

        let worker_tx = tx.clone();
        spawn(move || worker(cmd_rx, worker_tx));

        Self { cmd_tx }
    }

    pub fn send(&self, command: CoreCommand) {
        if let Err(error) = self.cmd_tx.send(command) {
            eprintln!("worker ядра недоступен: {error}");
        }
    }
}

pub fn audio_config() -> AudioConfig {
    AudioConfig {
        sample_rate: AUDIO_SAMPLE_RATE,
        channels: AUDIO_CHANNELS,
        buffer_size: AUDIO_BUFFER_SIZE,
    }
}

pub fn server_address() -> String {
    format!("{SERVER_BIND_ADDR}:{SERVER_PORT}")
}

pub fn read_bool_setting(key: &str) -> bool {
    match get_bool_setting(key.to_string()) {
        Ok(value) => value.unwrap_or(false),
        Err(error) => {
            eprintln!("чтение настройки {key}: {error}");
            false
        }
    }
}

pub fn read_string_setting(key: &str) -> Option<String> {
    match get_string_setting(key.to_string()) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("чтение настройки {key}: {error}");
            None
        }
    }
}

fn spawn_discovery_consumer(tx: Sender<Message>) {
    spawn(move || loop {
        match next_discovery_event() {
            Some(event) => send(&tx, Message::DiscoveryEvent(event)),
            None => {
                let message = Message::DiscoveryStreamEnded(
                    "канал событий обнаружения закрыт".to_string(),
                );
                send(&tx, message);
                break;
            }
        }
    });
}

fn spawn_connection_consumer(tx: Sender<Message>) {
    spawn(move || loop {
        match next_connection_event() {
            Some(event) => send(&tx, Message::ConnectionEvent(event)),
            None => {
                let message = Message::ConnectionStreamEnded(
                    "канал событий соединений закрыт".to_string(),
                );
                send(&tx, message);
                break;
            }
        }
    });
}

fn worker(cmd_rx: Receiver<CoreCommand>, tx: Sender<Message>) {
    for command in cmd_rx {
        dispatch(command, &tx);
    }
    eprintln!("канал команд ядра закрыт, worker завершается");
}

fn dispatch(command: CoreCommand, tx: &Sender<Message>) {
    match command {
        CoreCommand::SaveDeviceName(name) => on_save_device_name(tx, name),
        CoreCommand::StartCoreFlows => on_start_core_flows(tx),
        CoreCommand::ToggleListening { listening, input } => {
            on_toggle_listening(tx, listening, input);
        }
        CoreCommand::ToggleSpeakers { speakers, output } => {
            on_toggle_speakers(tx, speakers, output);
        }
        CoreCommand::SetInputDevice(id) => on_set_input_device(tx, id),
        CoreCommand::SetOutputDevice(id) => on_set_output_device(tx, id),
        CoreCommand::SetInputDefault => on_set_input_default(tx),
        CoreCommand::SetOutputDefault => on_set_output_default(tx),
        CoreCommand::LoadInputDevices => on_load_input_devices(tx),
        CoreCommand::LoadOutputDevices => on_load_output_devices(tx),
        CoreCommand::ToggleTheme(light) => on_toggle_theme(tx, light),
        CoreCommand::ConnectPeer(peer) => on_connect_peer(tx, peer),
        CoreCommand::DisconnectPeer(id) => on_disconnect_peer(tx, id),
    }
}

fn on_save_device_name(tx: &Sender<Message>, name: String) {
    let result = set_device_name(name).map_err(|e| e.to_string());
    send(tx, Message::DeviceNameSaved(result));
}

fn on_start_core_flows(tx: &Sender<Message>) {
    let mut failure = None;
    if let Err(error) = RUNTIME.block_on(start_discovery()) {
        send(tx, Message::CoreError(format!("обнаружение: {error}")));
        failure = Some(());
    }
    let address = server_address();
    if let Err(error) = RUNTIME.block_on(start_server(address)) {
        send(tx, Message::CoreError(format!("сервер: {error}")));
        failure = Some(());
    }
    restore_audio(tx);
    let result = match failure {
        Some(()) => Err("часть ядра не запустилась".to_string()),
        None => Ok(()),
    };
    send(tx, Message::CoreFlowsFinished(result));
}

fn restore_audio(tx: &Sender<Message>) {
    restore_listening(tx);
    restore_speakers(tx);
}

fn restore_listening(tx: &Sender<Message>) {
    if !read_bool_setting(SETTING_KEY_INPUT_LISTEN) {
        return;
    }
    let device = read_string_setting(SETTING_KEY_INPUT_DEVICE);
    match start_listening_micro(device, audio_config()) {
        Ok(()) => send(tx, Message::ListeningSet(true)),
        Err(error) => {
            send(tx, Message::CoreError(format!("микрофон: {error}")));
        }
    }
}

fn restore_speakers(tx: &Sender<Message>) {
    if !read_bool_setting(SETTING_KEY_OUTPUT_LISTEN) {
        return;
    }
    let device = read_string_setting(SETTING_KEY_OUTPUT_DEVICE);
    match start_speakers(device, audio_config()) {
        Ok(_) => send(tx, Message::SpeakersSet(true)),
        Err(error) => {
            send(tx, Message::CoreError(format!("динамик: {error}")));
        }
    }
}

fn on_toggle_listening(
    tx: &Sender<Message>,
    listening: bool,
    input: Option<String>,
) {
    if listening {
        match stop_listening_micro() {
            Ok(()) => {
                persist_bool(tx, SETTING_KEY_INPUT_LISTEN, false);
                send(tx, Message::ListeningSet(false));
            }
            Err(error) => report(tx, "микрофон", error),
        }
    } else {
        match start_listening_micro(input, audio_config()) {
            Ok(()) => {
                persist_bool(tx, SETTING_KEY_INPUT_LISTEN, true);
                send(tx, Message::ListeningSet(true));
            }
            Err(error) => report(tx, "микрофон", error),
        }
    }
}

fn on_toggle_speakers(
    tx: &Sender<Message>,
    speakers: bool,
    output: Option<String>,
) {
    if speakers {
        match stop_speakers() {
            Ok(()) => {
                persist_bool(tx, SETTING_KEY_OUTPUT_LISTEN, false);
                send(tx, Message::SpeakersSet(false));
            }
            Err(error) => report(tx, "динамик", error),
        }
    } else {
        match start_speakers(output, audio_config()) {
            Ok(_) => {
                persist_bool(tx, SETTING_KEY_OUTPUT_LISTEN, true);
                send(tx, Message::SpeakersSet(true));
            }
            Err(error) => report(tx, "динамик", error),
        }
    }
}

fn on_set_input_device(tx: &Sender<Message>, id: String) {
    let persist = set_string_setting(
        SETTING_KEY_INPUT_DEVICE.to_string(),
        id.clone(),
    );
    send(tx, Message::InputDevicePersisted(map_err(persist)));
    if let Err(error) = start_listening_micro(Some(id), audio_config()) {
        report(tx, "микрофон", error);
    }
}

fn on_set_output_device(tx: &Sender<Message>, id: String) {
    let persist = set_string_setting(
        SETTING_KEY_OUTPUT_DEVICE.to_string(),
        id.clone(),
    );
    send(tx, Message::OutputDevicePersisted(map_err(persist)));
    if let Err(error) = start_speakers(Some(id), audio_config()) {
        report(tx, "динамик", error);
    }
}

fn on_set_input_default(tx: &Sender<Message>) {
    let persist = delete_setting(SETTING_KEY_INPUT_DEVICE.to_string());
    send(tx, Message::InputDevicePersisted(map_err(persist)));
    if let Err(error) = start_listening_micro(None, audio_config()) {
        report(tx, "микрофон", error);
    }
}

fn on_set_output_default(tx: &Sender<Message>) {
    let persist = delete_setting(SETTING_KEY_OUTPUT_DEVICE.to_string());
    send(tx, Message::OutputDevicePersisted(map_err(persist)));
    if let Err(error) = start_speakers(None, audio_config()) {
        report(tx, "динамик", error);
    }
}

fn on_load_input_devices(tx: &Sender<Message>) {
    match list_audio_input_devices() {
        Ok(devices) => send(tx, Message::InputDevicesLoaded(devices)),
        Err(error) => report(tx, "список ввода", error),
    }
}

fn on_load_output_devices(tx: &Sender<Message>) {
    match list_audio_output_devices() {
        Ok(devices) => send(tx, Message::OutputDevicesLoaded(devices)),
        Err(error) => report(tx, "список вывода", error),
    }
}

fn on_toggle_theme(tx: &Sender<Message>, light: bool) {
    let result = set_bool_setting(SETTING_KEY_THEME.to_string(), light);
    send(tx, Message::ThemePersisted(map_err(result)));
}

fn on_connect_peer(tx: &Sender<Message>, peer: PeerInfo) {
    let tx = tx.clone();
    RUNTIME.spawn(async move {
        let result = connect_to_peer(peer)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string());
        send(&tx, Message::PeerActionFinished(result));
    });
}

fn on_disconnect_peer(tx: &Sender<Message>, id: String) {
    let tx = tx.clone();
    RUNTIME.spawn(async move {
        let result = disconnect_peer(id).await.map_err(|e| e.to_string());
        send(&tx, Message::PeerActionFinished(result));
    });
}

fn persist_bool(tx: &Sender<Message>, key: &str, value: bool) {
    if let Err(error) = set_bool_setting(key.to_string(), value) {
        send(tx, Message::CoreError(format!("настройка {key}: {error}")));
    }
}

fn report(tx: &Sender<Message>, context: &str, error: VoiceError) {
    send(tx, Message::CoreError(format!("{context}: {error}")));
}

fn map_err(result: Result<(), VoiceError>) -> Result<(), String> {
    result.map_err(|e| e.to_string())
}
