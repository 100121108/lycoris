mod clients;
mod log_filters;
mod setup;
mod toggles;

use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver};
use std::time::SystemTime;

pub use clients::ClientEntry;
pub use log_filters::{LogFilterState, FILTERS};
pub use setup::{SetupField, SetupState};
pub use toggles::{ToggleState, TOGGLES};

use crate::dns::{self, DnsEvent};
use crate::log::LogCategory;
use crate::rules::{self, ActiveRule};
use crate::tls;

pub enum Screen {
    PrivilegeRequired,
    Setup,
    Main,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MainFocus {
    Locks,
    LogFilters,
}

pub struct App {
    pub screen: Screen,
    pub setup: SetupState,
    pub toggles: ToggleState,
    pub log_filters: LogFilterState,
    pub main_focus: MainFocus,
    pub logs: Vec<(LogCategory, String)>,
    pub clients: Vec<ClientEntry>,
    active_rule: ActiveRule,
    dns_events: Option<Receiver<DnsEvent>>,
    tls_events: Option<Receiver<(LogCategory, String)>>,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let screen = if crate::privilege::has_elevation() {
            Screen::Setup
        } else {
            Screen::PrivilegeRequired
        };

        Self {
            screen,
            setup: SetupState::new(),
            toggles: ToggleState::new(),
            log_filters: LogFilterState::new(),
            main_focus: MainFocus::Locks,
            logs: Vec::new(),
            clients: Vec::new(),
            active_rule: rules::new_active_rule(),
            dns_events: None,
            tls_events: None,
            should_quit: false,
        }
    }

    pub fn submit_setup(&mut self) {
        if !self.setup.is_complete() {
            return;
        }

        let (dns_tx, dns_rx) = mpsc::channel();
        dns::spawn(
            self.setup.local_ip.clone(),
            self.setup.upstream_dns.clone(),
            self.active_rule.clone(),
            dns_tx,
        );
        self.dns_events = Some(dns_rx);

        let (tls_tx, tls_rx) = mpsc::channel();
        tls::spawn(self.setup.local_ip.clone(), self.active_rule.clone(), tls_tx);
        self.tls_events = Some(tls_rx);

        self.screen = Screen::Main;
    }

    pub fn poll_dns_events(&mut self) {
        let Some(rx) = &self.dns_events else {
            return;
        };

        let events: Vec<DnsEvent> = rx.try_iter().collect();

        for event in events {
            match event {
                DnsEvent::Log(category, line) => self.push_log(category, line),
                DnsEvent::Query { client_ip, seen_at } => self.record_client(client_ip, seen_at),
            }
        }
    }

    pub fn poll_tls_events(&mut self) {
        let Some(rx) = &self.tls_events else {
            return;
        };

        let events: Vec<(LogCategory, String)> = rx.try_iter().collect();
        for (category, line) in events {
            self.push_log(category, line);
        }
    }

    pub fn toggle_lock(&mut self) {
        self.toggles.toggle_selected();
        let active = self
            .toggles
            .enabled
            .iter()
            .position(|&enabled| enabled)
            .unwrap_or(rules::NONE);
        self.active_rule.store(active, Ordering::Relaxed);
    }

    pub fn toggle_focus(&mut self) {
        self.main_focus = match self.main_focus {
            MainFocus::Locks => MainFocus::LogFilters,
            MainFocus::LogFilters => MainFocus::Locks,
        };
    }

    pub fn select_next(&mut self) {
        match self.main_focus {
            MainFocus::Locks => self.toggles.next(),
            MainFocus::LogFilters => self.log_filters.next(),
        }
    }

    pub fn select_previous(&mut self) {
        match self.main_focus {
            MainFocus::Locks => self.toggles.previous(),
            MainFocus::LogFilters => self.log_filters.previous(),
        }
    }

    pub fn activate_selected(&mut self) {
        match self.main_focus {
            MainFocus::Locks => self.toggle_lock(),
            MainFocus::LogFilters => self.log_filters.toggle_selected(),
        }
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    fn push_log(&mut self, category: LogCategory, line: String) {
        self.logs.push((category, line));
        if self.logs.len() > 500 {
            self.logs.remove(0);
        }
    }

    fn record_client(&mut self, ip: String, seen_at: SystemTime) {
        match self.clients.iter_mut().find(|c| c.ip == ip) {
            Some(entry) => entry.last_seen = seen_at,
            None => self.clients.push(ClientEntry { ip, last_seen: seen_at }),
        }
        self.clients.sort_by(|a, b| b.last_seen.cmp(&a.last_seen));
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
