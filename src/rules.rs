use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub struct LockRule {
    pub hosts: &'static [&'static str],
    pub blocked_lengths: &'static [(u16, u16)],
}

impl LockRule {
    pub fn matches_host(&self, name: &str) -> bool {
        let name = name.trim_end_matches('.').to_lowercase();
        self.hosts.iter().any(|suffix| name.ends_with(suffix))
    }

    pub fn blocks_length(&self, length: u16) -> bool {
        self.blocked_lengths
            .iter()
            .any(|&(lo, hi)| (lo..=hi).contains(&length))
    }
}

const PS5_RULE: LockRule = LockRule {
    hosts: &[
        "pushcl.np.communication.playstation.net",
        "crews-gta5-prod.ros.rockstargames.com",
        "prs-gta5-prod.ros.rockstargames.com",
        "tm-gta5-prod.ros.rockstargames.com",
    ],
    blocked_lengths: &[
        (1, 1),
        (10, 62),
        (80, 100),
        (128, 148),
        (200, 220),
        (280, 301),
        (280, 330),
        (303, 330),
        (530, 540),
        (550, 570),
        (580, 590),
        (650, 660),
        (700, 701),
    ],
};

const PS4_RULE: LockRule = LockRule {
    hosts: &[],
    blocked_lengths: &[],
};

const XBOX_RULE: LockRule = LockRule {
    hosts: &[],
    blocked_lengths: &[],
};

const RULES: [LockRule; 3] = [PS5_RULE, PS4_RULE, XBOX_RULE];

pub const NONE: usize = usize::MAX;

pub type ActiveRule = Arc<AtomicUsize>;

pub fn new_active_rule() -> ActiveRule {
    Arc::new(AtomicUsize::new(NONE))
}

pub fn rule_at(index: usize) -> Option<&'static LockRule> {
    RULES.get(index)
}

pub fn find_rule_index(name: &str) -> Option<usize> {
    RULES.iter().position(|rule| rule.matches_host(name))
}

pub fn is_active(active: &ActiveRule, index: usize) -> bool {
    active.load(Ordering::Relaxed) == index
}
