//! Streamer mode: a second mix, "Sintonia Stream", for OBS and the like.
//!
//! It is built from each channel's sink monitor, so it is independent of
//! what you hear: channel volumes, the ChatMix wheel, your headphone EQ and
//! virtual surround do not reach the stream.

use serde::{Deserialize, Serialize};

use crate::Channel;

/// Node name of the source OBS records from.
pub const STREAM_SOURCE: &str = "sintonia_stream";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamLevel {
    /// 0..=150 percent.
    pub volume: u8,
    pub mute: bool,
}

impl Default for StreamLevel {
    fn default() -> Self {
        Self {
            volume: 100,
            mute: false,
        }
    }
}

impl StreamLevel {
    /// Linear gain, with the same cubic curve as desktop volume sliders.
    pub fn gain(self) -> f32 {
        if self.mute {
            0.0
        } else {
            (self.volume.min(150) as f32 / 100.0).powi(3)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamSettings {
    /// Provide the "Sintonia Stream" source.
    pub enabled: bool,
    pub game: StreamLevel,
    pub chat: StreamLevel,
    pub media: StreamLevel,
    pub aux: StreamLevel,
    /// Sintonia Mic in the stream mix (off by default: OBS usually adds
    /// the mic as its own source).
    pub mic: StreamLevel,
}

impl Default for StreamSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            game: StreamLevel::default(),
            chat: StreamLevel::default(),
            media: StreamLevel::default(),
            aux: StreamLevel::default(),
            mic: StreamLevel {
                volume: 100,
                mute: true,
            },
        }
    }
}

impl StreamSettings {
    pub fn level(&self, ch: Channel) -> StreamLevel {
        match ch {
            Channel::Game => self.game,
            Channel::Chat => self.chat,
            Channel::Media => self.media,
            Channel::Aux => self.aux,
        }
    }

    pub fn level_mut(&mut self, ch: Channel) -> &mut StreamLevel {
        match ch {
            Channel::Game => &mut self.game,
            Channel::Chat => &mut self.chat,
            Channel::Media => &mut self.media,
            Channel::Aux => &mut self.aux,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gains_and_defaults() {
        let s = StreamSettings::default();
        assert!(!s.enabled && s.mic.mute && !s.game.mute);
        assert_eq!(s.game.gain(), 1.0);
        assert_eq!(s.mic.gain(), 0.0);
        let half = StreamLevel {
            volume: 50,
            mute: false,
        };
        assert_eq!(half.gain(), 0.125);
        let parsed: StreamSettings =
            serde_json::from_str(r#"{"enabled":true,"chat":{"volume":40}}"#).unwrap();
        assert!(parsed.enabled && parsed.chat.volume == 40 && !parsed.chat.mute);
    }
}
