use crate::log::LogCategory;

pub struct FilterItem {
    pub label: &'static str,
    pub category: LogCategory,
}

pub const FILTER_COUNT: usize = 4;

pub const FILTERS: [FilterItem; FILTER_COUNT] = [
    FilterItem {
        label: "DNS Queries",
        category: LogCategory::DnsQuery,
    },
    FilterItem {
        label: "DNS Redirects",
        category: LogCategory::DnsRedirect,
    },
    FilterItem {
        label: "TLS Connections",
        category: LogCategory::TlsConnection,
    },
    FilterItem {
        label: "TLS AppData",
        category: LogCategory::TlsAppData,
    },
];

pub struct LogFilterState {
    pub enabled: [bool; FILTER_COUNT],
    pub selected: usize,
}

impl LogFilterState {
    pub fn new() -> Self {
        Self {
            enabled: [false; FILTER_COUNT],
            selected: 0,
        }
    }

    pub fn next(&mut self) {
        self.selected = (self.selected + 1) % FILTER_COUNT;
    }

    pub fn previous(&mut self) {
        self.selected = (self.selected + FILTER_COUNT - 1) % FILTER_COUNT;
    }

    pub fn toggle_selected(&mut self) {
        self.enabled[self.selected] = !self.enabled[self.selected];
    }

    pub fn allows(&self, category: LogCategory) -> bool {
        if category == LogCategory::System {
            return true;
        }

        FILTERS
            .iter()
            .position(|item| item.category == category)
            .is_some_and(|i| self.enabled[i])
    }
}
