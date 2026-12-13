//! Virtual output channels on top of PipeWire.
//!
//! Each channel is a `pw-loopback` child process: its capture side is a
//! virtual sink ("Sintonia Game", ...) that apps play into, and its
//! playback side is a stream into the real headset sink. The user's
//! channel volume lives on the virtual sink (so the desktop mixer and
//! Sintonia agree); the ChatMix wheel is applied to the playback stream.

use std::collections::HashMap;
use std::process::{Child, Command, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::Value;
use sintonia_ipc::{Channel, Stream};

/// Substring of the ALSA sink name of supported headsets.
pub const HEADSET_SINK_HINT: &str = "SteelSeries_Arctis_Nova_7";

pub fn sink_name(ch: Channel) -> String {
    format!("sintonia_{}", ch.as_str())
}

fn output_name(ch: Channel) -> String {
    format!("sintonia_{}_out", ch.as_str())
}

fn pactl(args: &[&str]) -> Result<String> {
    let out = Command::new("pactl")
        .args(args)
        .output()
        .context("running pactl")?;
    if !out.status.success() {
        bail!(
            "pactl {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn pactl_json(what: &str) -> Result<Vec<Value>> {
    let text = pactl(&["-f", "json", "list", what])?;
    Ok(serde_json::from_str(&text)?)
}

/// Name of the real headset sink, if PipeWire has it.
pub fn find_headset_sink() -> Result<Option<String>> {
    Ok(pactl_json("sinks")?
        .iter()
        .filter_map(|s| s["name"].as_str())
        .find(|n| n.starts_with("alsa_output.") && n.contains(HEADSET_SINK_HINT))
        .map(str::to_owned))
}

pub fn default_sink() -> Result<String> {
    Ok(pactl(&["get-default-sink"])?.trim().to_owned())
}

pub fn set_default_sink(name: &str) -> Result<()> {
    pactl(&["set-default-sink", name]).map(drop)
}

/// Running virtual channels. Dropping it removes them.
pub struct Mixer {
    children: Vec<(Channel, Child)>,
    pub headset_sink: String,
}

impl Mixer {
    pub fn start(headset_sink: &str) -> Result<Self> {
        let mut children = Vec::new();
        for ch in Channel::ALL {
            let capture = format!(
                "media.class=Audio/Sink node.name={} node.description=\"Sintonia {}\" \
                 device.icon-name=audio-headset",
                sink_name(ch),
                ch.title()
            );
            // dont-fallback: if the headset disappears, never fall back to the
            // default sink (which may be one of our own sinks -> feedback loop).
            let playback = format!(
                "node.name={} node.description=\"Sintonia {} output\" application.name=Sintonia \
                 target.object={headset_sink} node.dont-reconnect=true node.dont-fallback=true",
                output_name(ch),
                ch.title()
            );
            let child = Command::new("pw-loopback")
                .args(["-n", &format!("sintonia-{}", ch.as_str())])
                .args(["-i", &capture, "-o", &playback])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .spawn()
                .context("starting pw-loopback (is pipewire installed?)")?;
            children.push((ch, child));
        }
        let mixer = Self {
            children,
            headset_sink: headset_sink.to_owned(),
        };
        mixer.wait_ready()?;
        Ok(mixer)
    }

    fn wait_ready(&self) -> Result<()> {
        for _ in 0..50 {
            let sinks = pactl_json("sinks")?;
            let ready = Channel::ALL.iter().all(|ch| {
                let n = sink_name(*ch);
                sinks.iter().any(|s| s["name"] == n.as_str())
            });
            if ready {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        bail!("virtual sinks did not appear in PipeWire")
    }

    /// True while every pw-loopback child is alive.
    pub fn healthy(&mut self) -> bool {
        self.children
            .iter_mut()
            .all(|(_, c)| matches!(c.try_wait(), Ok(None)))
    }
}

impl Drop for Mixer {
    fn drop(&mut self) {
        for (_, child) in &mut self.children {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Volume and mute of a channel's virtual sink.
pub fn channel_volume(ch: Channel) -> Result<(u8, bool)> {
    let name = sink_name(ch);
    let sinks = pactl_json("sinks")?;
    let sink = sinks
        .iter()
        .find(|s| s["name"] == name.as_str())
        .context("channel sink missing")?;
    Ok((
        percent_of(&sink["volume"]),
        sink["mute"].as_bool().unwrap_or(false),
    ))
}

fn percent_of(volume: &Value) -> u8 {
    volume
        .as_object()
        .and_then(|m| m.values().next())
        .and_then(|v| v["value_percent"].as_str())
        .and_then(|p| p.trim_end_matches('%').parse::<u32>().ok())
        .unwrap_or(100)
        .min(255) as u8
}

pub fn set_channel_volume(ch: Channel, percent: u8) -> Result<()> {
    pactl(&["set-sink-volume", &sink_name(ch), &format!("{percent}%")]).map(drop)
}

pub fn set_channel_mute(ch: Channel, mute: bool) -> Result<()> {
    pactl(&[
        "set-sink-mute",
        &sink_name(ch),
        if mute { "1" } else { "0" },
    ])
    .map(drop)
}

/// Apply the ChatMix wheel: volume of each channel's output stream.
pub fn set_wheel(levels: &[(Channel, u8)]) -> Result<()> {
    let inputs = pactl_json("sink-inputs")?;
    for (ch, pct) in levels {
        let name = output_name(*ch);
        if let Some(idx) = inputs
            .iter()
            .find(|i| i["properties"]["node.name"] == name.as_str())
            .and_then(|i| i["index"].as_u64())
        {
            pactl(&[
                "set-sink-input-volume",
                &idx.to_string(),
                &format!("{pct}%"),
            ])?;
        }
    }
    Ok(())
}

/// App streams (excluding Sintonia's own), with the channel they play into.
pub fn streams() -> Result<Vec<Stream>> {
    let sinks: HashMap<u64, String> = pactl_json("sinks")?
        .iter()
        .filter_map(|s| Some((s["index"].as_u64()?, s["name"].as_str()?.to_owned())))
        .collect();
    let mut out = Vec::new();
    for i in pactl_json("sink-inputs")? {
        let props = &i["properties"];
        if props["node.name"]
            .as_str()
            .is_some_and(|n| n.starts_with("sintonia_"))
        {
            continue;
        }
        let app = props["application.name"]
            .as_str()
            .or(props["application.process.binary"].as_str())
            .or(props["node.name"].as_str())
            .unwrap_or("unknown")
            .to_owned();
        let channel = i["sink"]
            .as_u64()
            .and_then(|s| sinks.get(&s))
            .and_then(|n| n.strip_prefix("sintonia_"))
            .and_then(Channel::parse);
        let Some(index) = i["index"].as_u64() else {
            continue;
        };
        out.push(Stream {
            index: index as u32,
            app,
            channel,
        });
    }
    Ok(out)
}

/// Searchable text for routing rules: app name + binary, lowercase.
pub fn stream_match_text(index: u32) -> Result<Option<String>> {
    for i in pactl_json("sink-inputs")? {
        if i["index"].as_u64() == Some(index as u64) {
            let p = &i["properties"];
            if p["node.name"]
                .as_str()
                .is_some_and(|n| n.starts_with("sintonia_"))
            {
                return Ok(None);
            }
            let text = [
                "application.name",
                "application.process.binary",
                "application.id",
            ]
            .iter()
            .filter_map(|k| p[*k].as_str())
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
            return Ok(Some(text));
        }
    }
    Ok(None)
}

pub fn move_stream(index: u32, ch: Channel) -> Result<()> {
    pactl(&["move-sink-input", &index.to_string(), &sink_name(ch)]).map(drop)
}

/// Spawn `pactl subscribe`; calls `on_new` with each new sink-input index.
pub fn watch_new_streams(mut on_new: impl FnMut(u32) + Send + 'static) -> Result<()> {
    use std::io::{BufRead, BufReader};
    let mut child = Command::new("pactl")
        .arg("subscribe")
        .stdout(Stdio::piped())
        .spawn()
        .context("running pactl subscribe")?;
    let stdout = child.stdout.take().context("no stdout")?;
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            // Event 'new' on sink-input #123
            if let Some(rest) = line.strip_prefix("Event 'new' on sink-input #")
                && let Ok(idx) = rest.trim().parse()
            {
                on_new(idx);
            }
        }
        let _ = child.wait();
    });
    Ok(())
}

/// Map the wheel (game, chat; 0..=100 each) to per-channel output levels.
/// Media and Aux are not affected by the wheel, as in Sonar.
pub fn wheel_levels(game: u8, chat: u8) -> [(Channel, u8); 2] {
    [
        (Channel::Game, game.min(100)),
        (Channel::Chat, chat.min(100)),
    ]
}
