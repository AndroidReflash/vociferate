#[derive(Clone)]
pub struct DiscoveredDevice {
    pub id: String,
    pub name: String,
    pub address: String,
    pub port: u16,
    pub saying_something: bool,
    pub is_selected: bool,
}
