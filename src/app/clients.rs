use std::time::SystemTime;

pub struct ClientEntry {
    pub ip: String,
    pub last_seen: SystemTime,
}
