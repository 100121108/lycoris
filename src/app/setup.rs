#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SetupField {
    LocalIp,
    UpstreamDns,
}

impl SetupField {
    pub const ALL: [SetupField; 2] = [SetupField::LocalIp, SetupField::UpstreamDns];

    pub fn label(&self) -> &'static str {
        match self {
            SetupField::LocalIp => "Local IP Address",
            SetupField::UpstreamDns => "Upstream DNS",
        }
    }
}

pub struct SetupState {
    pub local_ip: String,
    pub upstream_dns: String,
    pub focused: SetupField,
}

impl SetupState {
    pub fn new() -> Self {
        Self {
            local_ip: crate::net::local_ip().unwrap_or_default(),
            upstream_dns: "1.1.1.1".to_string(),
            focused: SetupField::LocalIp,
        }
    }

    pub fn next_field(&mut self) {
        let idx = SetupField::ALL.iter().position(|f| *f == self.focused).unwrap_or(0);
        self.focused = SetupField::ALL[(idx + 1) % SetupField::ALL.len()];
    }

    pub fn previous_field(&mut self) {
        let idx = SetupField::ALL.iter().position(|f| *f == self.focused).unwrap_or(0);
        self.focused = SetupField::ALL[(idx + SetupField::ALL.len() - 1) % SetupField::ALL.len()];
    }

    pub fn field(&self, field: SetupField) -> &str {
        match field {
            SetupField::LocalIp => &self.local_ip,
            SetupField::UpstreamDns => &self.upstream_dns,
        }
    }

    pub fn push_char(&mut self, c: char) {
        self.focused_field_mut().push(c);
    }

    pub fn pop_char(&mut self) {
        self.focused_field_mut().pop();
    }

    pub fn is_complete(&self) -> bool {
        !self.local_ip.trim().is_empty() && !self.upstream_dns.trim().is_empty()
    }

    fn focused_field_mut(&mut self) -> &mut String {
        match self.focused {
            SetupField::LocalIp => &mut self.local_ip,
            SetupField::UpstreamDns => &mut self.upstream_dns,
        }
    }
}
