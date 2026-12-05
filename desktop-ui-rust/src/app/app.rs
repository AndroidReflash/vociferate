use std::sync::mpsc::{Receiver, Sender};

use vociferate_core::uniffi_exports::AudioDevice;
use vociferate_core::uniffi_exports::ConnectionEvent;
use vociferate_core::uniffi_exports::DiscoveryEvent;
use vociferate_core::uniffi_exports::PeerInfo;

use crate::app::discovered_device::DiscoveredDevice;
use crate::app::core::Core;
use crate::app::message::Message;
use crate::app::screen::Screen;

pub struct App {
    pub screen: Screen,
    pub device_name: String,
    pub name_input: String,
    pub start_error: Option<String>,
    pub devices: Vec<DiscoveredDevice>,
    pub error_message: Option<String>,
    pub listening: bool,
    pub speakers: bool,
    pub input_device: Option<String>,
    pub output_device: Option<String>,
    pub input_devices: Vec<AudioDevice>,
    pub output_devices: Vec<AudioDevice>,
    pub settings_input_expanded: bool,
    pub settings_output_expanded: bool,
    pub light: bool,
    pub tx: Sender<Message>,
    pub rx: Receiver<Message>,
    pub core: Core,
}

pub fn handle_discovery_event(app: &mut App, event: DiscoveryEvent) {
    match event {
        DiscoveryEvent::PeersAdded(peers) => upsert_peers(app, peers),
        DiscoveryEvent::PeersUpdated(peers) => upsert_peers(app, peers),
        DiscoveryEvent::PeersRemoved(ids) => remove_peers(app, ids),
    }
}

pub fn handle_connection_event(app: &mut App, event: ConnectionEvent) {
    match event {
        ConnectionEvent::Connected(peer) => {
            set_selected(app, &peer.id, true);
        }
        ConnectionEvent::Disconnected(id) => {
            set_selected(app, &id, false);
        }
        ConnectionEvent::Error(message) => {
            app.error_message = Some(message);
        }
        ConnectionEvent::AudioData(_) => {}
    }
}

fn upsert_peers(app: &mut App, peers: Vec<PeerInfo>) {
    for peer in peers {
        let selected = app
            .devices
            .iter()
            .find(|d| d.id == peer.id)
            .map(|d| d.is_selected)
            .unwrap_or(false);
        let device = DiscoveredDevice {
            id: peer.id,
            name: peer.name,
            address: peer.ip,
            port: peer.port,
            saying_something: peer.is_active_micro,
            is_selected: selected,
        };
        match app.devices.iter_mut().find(|d| d.id == device.id) {
            Some(existing) => *existing = device,
            None => app.devices.push(device),
        }
    }
}

fn remove_peers(app: &mut App, ids: Vec<String>) {
    app.devices.retain(|d| !ids.contains(&d.id));
}

fn set_selected(app: &mut App, id: &str, selected: bool) {
    if let Some(device) = app.devices.iter_mut().find(|d| d.id == id) {
        device.is_selected = selected;
    }
}
