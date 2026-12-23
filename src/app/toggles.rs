pub struct ToggleItem {
    pub label: &'static str,
    pub available: bool,
}

pub const TOGGLES: [ToggleItem; 3] = [
    ToggleItem {
        label: "PS5 Lock",
        available: true,
    },
    ToggleItem {
        label: "PS4 Lock",
        available: false,
    },
    ToggleItem {
        label: "Xbox Lock",
        available: false,
    },
];

pub struct ToggleState {
    pub enabled: [bool; TOGGLES.len()],
    pub selected: usize,
}

impl ToggleState {
    pub fn new() -> Self {
        Self {
            enabled: [false; TOGGLES.len()],
            selected: 0,
        }
    }

    pub fn next(&mut self) {
        self.selected = self.find(1);
    }

    pub fn previous(&mut self) {
        self.selected = self.find(TOGGLES.len() - 1);
    }

    pub fn toggle_selected(&mut self) {
        if !TOGGLES[self.selected].available {
            return;
        }

        if self.enabled[self.selected] {
            self.enabled[self.selected] = false;
        } else {
            self.enabled = [false; TOGGLES.len()];
            self.enabled[self.selected] = true;
        }
    }

    fn find(&self, step: usize) -> usize {
        let len = TOGGLES.len();
        let mut idx = self.selected;

        for _ in 0..len {
            idx = (idx + step) % len;
            if TOGGLES[idx].available {
                return idx;
            }
        }

        self.selected
    }
}
