use vociferate_core::uniffi_exports::PeerInfo;

pub enum CoreCommand {
    SaveDeviceName(String),
    StartCoreFlows,
    ToggleListening {
        listening: bool,
        input: Option<String>,
    },
    ToggleSpeakers {
        speakers: bool,
        output: Option<String>,
    },
    SetInputDevice(String),
    SetOutputDevice(String),
    SetInputDefault,
    SetOutputDefault,
    LoadInputDevices,
    LoadOutputDevices,
    ToggleTheme(bool),
    ConnectPeer(PeerInfo),
    DisconnectPeer(String),
}
