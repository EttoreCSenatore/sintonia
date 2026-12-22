//! JSON-lines protocol over a Unix socket in $XDG_RUNTIME_DIR.
//! One request per line, one response per line.

pub mod app;
pub mod autostart;
pub mod eq;
pub mod look;
pub mod mic;
pub mod stream;

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;

pub use app::{AppPatch, AppSettings};
pub use eq::{Band, ChannelEq, FilterKind};
pub use mic::{MicPatch, MicSettings};
use serde::{Deserialize, Serialize};
pub use sintonia_device::{CallAction, Setting, Status};
pub use stream::{LevelPatch, StreamLevel, StreamPatch, StreamSettings};

/// Virtual output channels, like Sonar's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Game,
    Chat,
    Media,
    Aux,
}

impl Channel {
    pub const ALL: [Channel; 4] = [Channel::Game, Channel::Chat, Channel::Media, Channel::Aux];

    pub fn as_str(self) -> &'static str {
        match self {
            Channel::Game => "game",
            Channel::Chat => "chat",
            Channel::Media => "media",
            Channel::Aux => "aux",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Channel::Game => "Game",
            Channel::Chat => "Chat",
            Channel::Media => "Media",
            Channel::Aux => "Aux",
        }
    }

    pub fn parse(s: &str) -> Option<Channel> {
        Channel::ALL
            .into_iter()
            .find(|c| c.as_str() == s.to_ascii_lowercase())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    GetState,
    /// Change a headset setting; it is saved and re-applied on reconnect.
    Set {
        setting: Setting,
    },
    /// Channel volume 0..=150 percent (before the ChatMix wheel is applied).
    SetVolume {
        channel: Channel,
        volume: u8,
    },
    SetMute {
        channel: Channel,
        mute: bool,
    },
    /// Send apps whose name or binary contains `pattern` to `channel`.
    AddRoute {
        pattern: String,
        channel: Channel,
    },
    RemoveRoute {
        pattern: String,
    },
    /// Move one running stream now (index from `pactl list sink-inputs`).
    MoveStream {
        index: u32,
        channel: Channel,
    },
    /// Per-channel parametric EQ (runs in PipeWire, not on the headset).
    SetEq {
        channel: Channel,
        eq: ChannelEq,
    },
    /// Save or replace a user EQ preset.
    SaveEqPreset {
        name: String,
        eq: ChannelEq,
    },
    DeleteEqPreset {
        name: String,
    },
    /// Microphone processing ("Sintonia Mic"): the fields to change.
    SetMic {
        mic: MicPatch,
    },
    /// Parametric EQ on the processed microphone.
    SetMicEq {
        eq: ChannelEq,
    },
    /// Virtual 7.1 surround on the Game channel (HRTF to stereo).
    SetSurround {
        on: bool,
    },
    /// Streamer mode: the "Sintonia Stream" mix for OBS (fields to change).
    SetStream {
        stream: StreamPatch,
    },
    /// App-wide settings (Settings dialog): the fields to change.
    SetApp {
        app: AppPatch,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChannelState {
    pub volume: u8,
    pub mute: bool,
    /// Volume after the ChatMix wheel, 0..=100 percent of `volume`.
    pub wheel: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stream {
    pub index: u32,
    pub app: String,
    pub channel: Option<Channel>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct State {
    pub device: Option<String>,
    pub status: Option<Status>,
    pub settings: Vec<Setting>,
    pub channels: Vec<(Channel, ChannelState)>,
    pub routes: Vec<(String, Channel)>,
    pub streams: Vec<Stream>,
    /// Parametric EQ of each channel.
    pub eq: Vec<(Channel, ChannelEq)>,
    /// User presets (built-in ones come from `eq::builtin_presets`).
    pub eq_presets: Vec<(String, ChannelEq)>,
    /// Set when the audio side could not start (e.g. headset sink missing).
    pub audio_error: Option<String>,
    pub mic: MicSettings,
    pub mic_eq: ChannelEq,
    /// True while "Sintonia Mic" is running.
    pub mic_running: bool,
    /// Why the mic chain is not running, when it should be.
    pub mic_error: Option<String>,
    /// Game is in virtual 7.1 surround.
    pub surround: bool,
    /// HRTF data is installed, so surround can be turned on.
    pub surround_available: bool,
    pub stream: StreamSettings,
    /// True while the "Sintonia Stream" source exists.
    pub stream_running: bool,
    pub stream_error: Option<String>,
    #[serde(default)]
    pub app: AppSettings,
    /// Daemon version, for the About page.
    #[serde(default)]
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)] // one reply per request: size is irrelevant
pub enum Response {
    Ok,
    State(State),
    Error { message: String },
}

/// On-device EQ presets (from SteelSeries GG / HeadsetControl), gains in dB.
pub const EQ_PRESETS: &[(&str, [f32; 10])] = &[
    ("Flat", [0.0; 10]),
    (
        "Bass",
        [3.5, 5.5, 4.0, 1.0, -1.5, -1.5, -1.0, -1.0, -1.0, -1.0],
    ),
    (
        "Focus",
        [-5.0, -3.5, -1.0, -3.5, -2.5, 4.0, 6.0, -3.5, 0.0, 0.0],
    ),
    (
        "Smiley",
        [3.0, 3.5, 1.5, -1.5, -4.0, -4.0, -2.5, 1.5, 3.0, 4.0],
    ),
];

pub use sintonia_device::EQ_BANDS_HZ;

pub fn socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    dir.join("sintonia.sock")
}

/// Send one request to the daemon and wait for the reply.
pub fn call(request: &Request) -> anyhow::Result<Response> {
    let path = socket_path();
    let mut stream = UnixStream::connect(&path).map_err(|e| {
        anyhow::anyhow!(
            "cannot reach sintoniad at {}: {e} (is the daemon running?)",
            path.display()
        )
    })?;
    let mut line = serde_json::to_string(request)?;
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply)?;
    Ok(serde_json::from_str(&reply)?)
}
