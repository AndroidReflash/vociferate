mod audio;
mod callback;
mod callback_discovery;
mod database;
mod discovery;
mod error;
mod network;
mod runtime;
mod state;
mod types;

pub use crate::audio::AudioConfig;
pub use crate::audio::AudioDevice;

pub use audio::list_audio_input_devices;
pub use audio::list_audio_output_devices;
pub use audio::start_listening_micro;
pub use audio::start_speakers;
pub use audio::stop_listening_micro;
pub use audio::stop_speakers;

pub use callback::next_connection_event;
pub use callback::ConnectionEvent;
pub use callback::CONNECTION_CHANNEL;

pub use callback_discovery::next_discovery_event;
pub use callback_discovery::DiscoveryEvent;
pub use callback_discovery::DISCOVERY_CHANNEL;

pub use database::delete_setting;
pub use database::get_bool_setting;
pub use database::get_device_name;
pub use database::get_string_setting;
pub use database::init_database;
pub use database::set_bool_setting;
pub use database::set_device_name;
pub use database::set_string_setting;

pub use discovery::start_discovery;

pub use error::VoiceError;

pub use network::connect_to_peer;
pub use network::disconnect_peer;
pub use network::start_server;

pub use runtime::RUNTIME;

pub use types::PeerInfo;
pub use types::SessionHandle;
