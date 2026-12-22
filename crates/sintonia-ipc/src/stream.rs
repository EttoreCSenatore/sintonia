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

/// A change to [`StreamLevel`]: only the fields that are set. Clients send just
/// what the user touched, so a stale view never overwrites the rest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LevelPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
}

impl LevelPatch {
    pub fn apply(self, s: &mut StreamLevel) {
        if let Some(v) = self.volume {
            s.volume = v;
        }
        if let Some(v) = self.mute {
            s.mute = v;
        }
    }
}

/// A change to [`StreamSettings`]: only the fields that are set. Clients send just
/// what the user touched, so a stale view never overwrites the rest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game: Option<LevelPatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat: Option<LevelPatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<LevelPatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aux: Option<LevelPatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic: Option<LevelPatch>,
}

impl StreamPatch {
    pub fn apply(self, s: &mut StreamSettings) {
        if let Some(v) = self.enabled {
            s.enabled = v;
        }
        if let Some(p) = self.game {
            p.apply(&mut s.game);
        }
        if let Some(p) = self.chat {
            p.apply(&mut s.chat);
        }
        if let Some(p) = self.media {
            p.apply(&mut s.media);
        }
        if let Some(p) = self.aux {
            p.apply(&mut s.aux);
        }
        if let Some(p) = self.mic {
            p.apply(&mut s.mic);
        }
    }
}

impl StreamPatch {
    /// Change one level: a channel's, or the mic's (None).
    pub fn level(ch: Option<Channel>, level: LevelPatch) -> Self {
        let mut p = Self::default();
        *match ch {
            Some(Channel::Game) => &mut p.game,
            Some(Channel::Chat) => &mut p.chat,
            Some(Channel::Media) => &mut p.media,
            Some(Channel::Aux) => &mut p.aux,
            None => &mut p.mic,
        } = Some(level);
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_keep_untouched_values() {
        let mut s = StreamSettings {
            enabled: true,
            ..Default::default()
        };
        s.chat.mute = true;
        let p = StreamPatch::level(
            Some(Channel::Chat),
            LevelPatch {
                volume: Some(40),
                mute: None,
            },
        );
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(json, r#"{"chat":{"volume":40}}"#);
        serde_json::from_str::<StreamPatch>(&json)
            .unwrap()
            .apply(&mut s);
        assert!(s.enabled && s.chat.mute && s.chat.volume == 40 && s.game.volume == 100);
        // A client that still sends everything replaces everything.
        let all = serde_json::to_string(&StreamSettings::default()).unwrap();
        serde_json::from_str::<StreamPatch>(&all)
            .unwrap()
            .apply(&mut s);
        assert_eq!(s, StreamSettings::default());
    }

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
