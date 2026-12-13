//! Microphone processing settings ("Sintonia Mic", like Sonar's ClearCast).

use serde::{Deserialize, Serialize};

/// Voice processing on the headset mic. Noise reduction, keyboard-click
/// suppression, auto gain and the rumble filter come from WebRTC (the same
/// engine browsers use for calls); gain and EQ run in a filter-chain after
/// it. (No noise gate yet: PipeWire 1.6's builtin `noisegate` clamps its
/// Level input to 0 and never measures the signal; WebRTC noise reduction
/// already silences background noise between words.)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MicSettings {
    /// Provide "Sintonia Mic" and make it the default input.
    pub enabled: bool,
    pub noise_suppression: bool,
    /// Transient suppression: keyboard and mouse clicks.
    pub keyboard_suppression: bool,
    /// Keep your voice at a steady level (WebRTC AGC).
    pub auto_gain: bool,
    /// Cut low rumble (WebRTC high-pass filter).
    pub high_pass: bool,
    /// Output gain after processing, in dB.
    pub gain_db: f32,
}

impl Default for MicSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            noise_suppression: true,
            keyboard_suppression: true,
            auto_gain: false,
            high_pass: true,
            gain_db: 0.0,
        }
    }
}

/// Node name of "Sintonia Mic", the source apps record from.
pub const MIC_SOURCE: &str = "sintonia_mic";
/// Stream with the voice after noise reduction, before gain and EQ: what
/// the level meter shows.
pub const MIC_CLEAN: &str = "sintonia_mic_clean";

pub const GAIN_RANGE: (f32, f32) = (-12.0, 24.0);

impl MicSettings {
    /// Keep values in range; anything non-numeric falls back to the default.
    pub fn clamped(mut self) -> Self {
        self.gain_db = if self.gain_db.is_finite() {
            self.gain_db.clamp(GAIN_RANGE.0, GAIN_RANGE.1)
        } else {
            Self::default().gain_db
        };
        self
    }

    /// The WebRTC options; changing them restarts the noise-reduction stage.
    pub fn webrtc(&self) -> [bool; 4] {
        [
            self.noise_suppression,
            self.keyboard_suppression,
            self.auto_gain,
            self.high_pass,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_and_defaults() {
        let s = MicSettings {
            gain_db: f32::NAN,
            ..Default::default()
        }
        .clamped();
        assert_eq!(s.gain_db, 0.0);
        let s = MicSettings {
            gain_db: 99.0,
            ..Default::default()
        }
        .clamped();
        assert_eq!(s.gain_db, 24.0);
        let parsed: MicSettings = serde_json::from_str(r#"{"auto_gain":true}"#).unwrap();
        assert!(parsed.auto_gain && parsed.enabled && parsed.noise_suppression);
    }
}
