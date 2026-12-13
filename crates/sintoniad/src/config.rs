use std::collections::BTreeMap;
use std::mem::discriminant;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sintonia_ipc::{AppSettings, Channel, ChannelEq, MicSettings, Setting, StreamSettings};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// How often to ask the headset for battery status (the wheel is pushed).
    pub poll_ms: u64,
    /// Headset settings, re-applied every time the headset connects.
    pub settings: Vec<Setting>,
    /// App routing: substring of app name/binary -> channel.
    pub routes: Vec<Route>,
    /// Parametric EQ per channel.
    pub eq: BTreeMap<Channel, ChannelEq>,
    /// User EQ presets.
    pub eq_presets: Vec<NamedEq>,
    /// Microphone processing ("Sintonia Mic").
    pub mic: MicSettings,
    pub mic_eq: ChannelEq,
    /// Virtual 7.1 surround on the Game channel.
    pub surround: bool,
    /// Streamer mode ("Sintonia Stream").
    pub stream: StreamSettings,
    /// Settings dialog: defaults, notifications, window behaviour.
    pub app: AppSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NamedEq {
    pub name: String,
    pub eq: ChannelEq,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Route {
    pub pattern: String,
    pub channel: Channel,
}

impl Default for Config {
    fn default() -> Self {
        let route = |p: &str, c| Route {
            pattern: p.into(),
            channel: c,
        };
        Self {
            poll_ms: 1000,
            settings: Vec::new(),
            eq: BTreeMap::new(),
            eq_presets: Vec::new(),
            mic: MicSettings::default(),
            mic_eq: ChannelEq::default(),
            surround: false,
            stream: StreamSettings::default(),
            app: AppSettings::default(),
            routes: vec![
                route("discord", Channel::Chat),
                route("vesktop", Channel::Chat),
                route("teamspeak", Channel::Chat),
                route("mumble", Channel::Chat),
                route("element", Channel::Chat),
                route("zoom", Channel::Chat),
                route("spotify", Channel::Media),
                route("vlc", Channel::Media),
                route("mpv", Channel::Media),
                route("elisa", Channel::Media),
            ],
        }
    }
}

pub fn path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("sintonia").join("config.toml")
}

impl Config {
    pub fn load() -> Result<Self> {
        let p = path();
        match std::fs::read_to_string(&p) {
            Ok(text) => toml::from_str(&text).with_context(|| format!("parsing {}", p.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("reading {}", p.display())),
        }
    }

    pub fn save(&self) -> Result<()> {
        let p = path();
        std::fs::create_dir_all(p.parent().unwrap())?;
        let tmp = p.with_extension("toml.tmp");
        std::fs::write(&tmp, toml::to_string_pretty(self)?)?;
        std::fs::rename(tmp, p)?;
        Ok(())
    }

    /// Keep one value per kind of setting.
    pub fn remember(&mut self, s: Setting) {
        self.settings
            .retain(|old| discriminant(old) != discriminant(&s));
        self.settings.push(s);
    }

    pub fn route_for(&self, text: &str) -> Option<Channel> {
        self.routes
            .iter()
            .find(|r| text.contains(&r.pattern.to_lowercase()))
            .map(|r| r.channel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_toml_and_keeps_one_value_per_setting() {
        let mut c = Config::default();
        c.remember(Setting::Sidetone(1));
        c.remember(Setting::Sidetone(3));
        c.remember(Setting::Equalizer([1.0; 10]));
        let autoeq = ChannelEq::from_autoeq(sintonia_ipc::eq::NOVA7_AUTOEQ).unwrap();
        c.eq.insert(Channel::Game, autoeq.clone());
        c.eq_presets.push(NamedEq {
            name: "Mine".into(),
            eq: autoeq.clone(),
        });
        let back: Config = toml::from_str(&toml::to_string_pretty(&c).unwrap()).unwrap();
        assert_eq!(
            back.settings,
            vec![Setting::Sidetone(3), Setting::Equalizer([1.0; 10])]
        );
        assert_eq!(back.route_for("vesktop vesktop"), Some(Channel::Chat));
        assert_eq!(back.route_for("firefox"), None);
        assert_eq!(back.eq.get(&Channel::Game), Some(&autoeq));
        assert_eq!(back.eq_presets[0].eq, autoeq);
    }
}
