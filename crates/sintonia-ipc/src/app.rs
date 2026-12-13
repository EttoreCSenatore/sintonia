//! App-wide settings (the Settings dialog): defaults, notifications and
//! window behaviour. Kept by the daemon with the rest of the config.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    /// Make "Sintonia Game" the default output while the daemon runs.
    pub make_default_output: bool,
    /// Make "Sintonia Mic" the default input while it runs.
    pub make_default_input: bool,
    pub notify_low_battery: bool,
    /// Warn at this battery level (and again at 5 %).
    pub low_battery_percent: u8,
    pub notify_charged: bool,
    /// The tray app starts with its window hidden.
    pub start_hidden: bool,
    /// Closing the window keeps Sintonia running in the tray.
    pub close_to_tray: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            make_default_output: true,
            make_default_input: true,
            notify_low_battery: true,
            low_battery_percent: 15,
            notify_charged: true,
            start_hidden: true,
            close_to_tray: true,
        }
    }
}

pub const LOW_BATTERY_RANGE: (u8, u8) = (5, 50);

impl AppSettings {
    pub fn clamped(mut self) -> Self {
        self.low_battery_percent = self
            .low_battery_percent
            .clamp(LOW_BATTERY_RANGE.0, LOW_BATTERY_RANGE.1);
        self
    }
}
