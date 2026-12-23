#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogCategory {
    System,
    DnsQuery,
    DnsRedirect,
    TlsConnection,
    TlsAppData,
}

const MAX_HOST_LEN: usize = 32;

pub fn truncate_host(name: &str) -> String {
    if name.chars().count() <= MAX_HOST_LEN {
        return name.to_string();
    }

    let head: String = name.chars().take(MAX_HOST_LEN - 3).collect();
    format!("{head}...")
}
