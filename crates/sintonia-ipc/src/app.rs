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

/// A change to [`AppSettings`]: only the fields that are set. Clients send just
/// what the user touched, so a stale view never overwrites the rest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub make_default_output: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub make_default_input: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_low_battery: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_battery_percent: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify_charged: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_to_tray: Option<bool>,
}

impl AppPatch {
    pub fn apply(self, s: &mut AppSettings) {
        if let Some(v) = self.make_default_output {
            s.make_default_output = v;
        }
        if let Some(v) = self.make_default_input {
            s.make_default_input = v;
        }
        if let Some(v) = self.notify_low_battery {
            s.notify_low_battery = v;
        }
        if let Some(v) = self.low_battery_percent {
            s.low_battery_percent = v;
        }
        if let Some(v) = self.notify_charged {
            s.notify_charged = v;
        }
        if let Some(v) = self.start_hidden {
            s.start_hidden = v;
        }
        if let Some(v) = self.close_to_tray {
            s.close_to_tray = v;
        }
    }
}
