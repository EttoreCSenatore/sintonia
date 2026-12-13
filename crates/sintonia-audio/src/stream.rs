//! Streamer mode: "Sintonia Stream", a source with its own mix of the
//! channels (and optionally Sintonia Mic), for OBS.
//!
//! One filter-chain process. Its input is an unconnected 9-channel stream
//! (AUX0..AUX8: game L/R, chat L/R, media L/R, aux L/R, mic); Sintonia
//! links each channel's sink monitor to it. Monitors carry the apps' audio
//! before the channel volume, wheel, EQ and surround, so the stream mix is
//! independent of what you hear. Gains are live params.

use std::collections::HashSet;
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use sintonia_ipc::mic::MIC_SOURCE;
use sintonia_ipc::stream::STREAM_SOURCE;
use sintonia_ipc::{Channel, StreamSettings};

use super::{CONF_HEADER, q, set_props, sink_name};

pub(crate) const INPUT: &str = "sintonia_stream_in";

/// Graph inputs in port order: (gain node, mixer it feeds, mixer input).
fn inputs() -> Vec<(String, &'static [&'static str])> {
    let mut v: Vec<(String, &'static [&'static str])> = Vec::new();
    for ch in Channel::ALL {
        v.push((format!("g_{}_l", ch.as_str()), &["mixL"]));
        v.push((format!("g_{}_r", ch.as_str()), &["mixR"]));
    }
    v.push(("g_mic".into(), &["mixL", "mixR"]));
    v
}

fn conf() -> String {
    let (mut nodes, mut links, mut ins) = (String::new(), String::new(), Vec::new());
    let mut slot = std::collections::HashMap::new();
    for (name, mixers) in inputs() {
        nodes += &format!(
            "          {{ type = builtin name = {name} label = linear control = {{ \"Mult\" = 0.0 \"Add\" = 0.0 }} }}\n"
        );
        ins.push(format!("\"{name}:In\""));
        for mix in mixers {
            let n = slot.entry(*mix).or_insert(0);
            *n += 1;
            links += &format!("          {{ output = \"{name}:Out\" input = \"{mix}:In {n}\" }}\n");
        }
    }
    nodes += "          { type = builtin name = mixL label = mixer }\n";
    nodes += "          { type = builtin name = mixR label = mixer }\n";
    let positions: Vec<String> = (0..ins.len()).map(|i| format!("AUX{i}")).collect();
    format!(
        r#"{CONF_HEADER}
  {{ name = libpipewire-module-filter-chain
    args = {{
      node.description = "Sintonia Stream"
      media.name = "Sintonia Stream"
      filter.graph = {{
        nodes = [
{nodes}        ]
        links = [
{links}        ]
        inputs = [ {ins} ]
        outputs = [ "mixL:Out" "mixR:Out" ]
      }}
      capture.props = {{
        node.name = {input}
        node.description = "Sintonia Stream mix"
        node.autoconnect = false
        # Passive: the links from the channel monitors and the mic must not
        # keep them (and the headset) running. The mix only runs while
        # something records "Sintonia Stream".
        node.passive = true
        audio.channels = {count}
        audio.position = [ {positions} ]
      }}
      playback.props = {{
        node.name = {source}
        node.description = "Sintonia Stream"
        media.class = Audio/Source
        device.icon-name = media-record
        audio.channels = 2
        audio.position = [ FL FR ]
      }}
    }}
  }}
]
"#,
        ins = ins.join(" "),
        count = ins.len(),
        positions = positions.join(" "),
        input = q(INPUT),
        source = q(STREAM_SOURCE),
    )
}

fn params(s: &StreamSettings) -> String {
    let mut p = String::new();
    for ch in Channel::ALL {
        let g = s.level(ch).gain();
        for side in ["l", "r"] {
            p += &format!("\"g_{}_{side}:Mult\" {g:.6} ", ch.as_str());
        }
    }
    p += &format!("\"g_mic:Mult\" {:.6}", s.mic.gain());
    p
}

/// Which input of the mix each existing output port should feed.
/// Stereo channels: FL -> L, FR -> R. Game in 7.1: sides and rears join
/// their side, the centre goes to both, LFE is left out.
fn wanted_links(outputs: &str) -> Vec<(String, String)> {
    let mut want = Vec::new();
    for (i, ch) in Channel::ALL.into_iter().enumerate() {
        let (l, r) = (
            format!("{INPUT}:input_AUX{}", 2 * i),
            format!("{INPUT}:input_AUX{}", 2 * i + 1),
        );
        let prefix = format!("{}:monitor_", sink_name(ch));
        for port in outputs.lines().filter(|p| p.starts_with(&prefix)) {
            let targets: &[&String] = match &port[prefix.len()..] {
                "FL" | "SL" | "RL" => &[&l],
                "FR" | "SR" | "RR" => &[&r],
                "FC" => &[&l, &r],
                _ => &[],
            };
            for t in targets {
                want.push((port.to_owned(), (*t).clone()));
            }
        }
    }
    let mic = format!("{MIC_SOURCE}:capture_MONO");
    if outputs.lines().any(|p| p == mic) {
        want.push((mic, format!("{INPUT}:input_AUX8")));
    }
    want
}

fn pw_link(args: &[&str]) -> Result<String> {
    let out = Command::new("pw-link")
        .args(args)
        .output()
        .context("running pw-link")?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Existing links as (output port, input port).
pub fn current_links() -> Result<HashSet<(String, String)>> {
    let mut set = HashSet::new();
    let mut from = String::new();
    for line in pw_link(&["-l"])?.lines() {
        if !line.starts_with(' ') {
            from = line.to_owned();
        } else if let Some(to) = line.trim().strip_prefix("|-> ") {
            set.insert((from.clone(), to.to_owned()));
        }
    }
    Ok(set)
}

/// The running stream mix. Dropping it removes "Sintonia Stream".
pub struct StreamMix {
    child: Child,
    /// Something records "Sintonia Stream": only then are the channel
    /// monitors and the mic linked in, so they don't run for nothing.
    wanted: bool,
}

impl StreamMix {
    pub fn start(s: &StreamSettings) -> Result<Self> {
        let child = super::spawn_pipewire("stream.conf", &conf())?;
        let mut me = Self {
            child,
            wanted: false,
        };
        for _ in 0..50 {
            if pw_link(&["-i"])?
                .lines()
                .any(|l| l == format!("{INPUT}:input_AUX0"))
            {
                me.update(s)?;
                return Ok(me);
            }
            sleep(Duration::from_millis(100));
        }
        bail!("Sintonia Stream did not appear in PipeWire")
    }

    pub fn update(&mut self, s: &StreamSettings) -> Result<()> {
        set_props(&params(s), || super::node_id("source-outputs", INPUT))
    }

    /// Alive, and with every monitor linked if wanted (adds missing links).
    pub fn healthy(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None)) && (!self.wanted || self.link().is_ok())
    }

    /// Mix only while something records "Sintonia Stream".
    pub fn demand(&mut self, wanted: bool) -> Result<()> {
        self.wanted = wanted;
        if wanted {
            return self.link();
        }
        let prefix = format!("{INPUT}:");
        for (from, to) in current_links()? {
            if to.starts_with(&prefix) {
                Command::new("pw-link").args(["-d", &from, &to]).output()?;
            }
        }
        Ok(())
    }

    fn link(&mut self) -> Result<()> {
        let have = current_links()?;
        for (from, to) in wanted_links(&pw_link(&["-o"])?) {
            if !have.contains(&(from.clone(), to.clone())) {
                let r = Command::new("pw-link").args([&from, &to]).output()?;
                if !r.status.success() {
                    bail!("cannot link {from} to {to}");
                }
            }
        }
        Ok(())
    }
}

impl Drop for StreamMix {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_and_links() {
        let c = conf();
        assert!(c.contains("audio.channels = 9"));
        assert!(c.contains("{ output = \"g_mic:Out\" input = \"mixL:In 5\" }"));
        assert!(c.contains("{ output = \"g_mic:Out\" input = \"mixR:In 5\" }"));
        assert!(c.contains("{ output = \"g_aux_r:Out\" input = \"mixR:In 4\" }"));
        let ports = "sintonia_game:monitor_FL\nsintonia_game:monitor_FC\nsintonia_game:monitor_LFE\nsintonia_chat:monitor_FR\nsintonia_mic:capture_MONO\nspotify:output_FL\n";
        let w = wanted_links(ports);
        assert!(w.contains(&(
            "sintonia_game:monitor_FL".into(),
            "sintonia_stream_in:input_AUX0".into()
        )));
        assert!(w.contains(&(
            "sintonia_game:monitor_FC".into(),
            "sintonia_stream_in:input_AUX1".into()
        )));
        assert!(w.contains(&(
            "sintonia_chat:monitor_FR".into(),
            "sintonia_stream_in:input_AUX3".into()
        )));
        assert!(w.contains(&(
            "sintonia_mic:capture_MONO".into(),
            "sintonia_stream_in:input_AUX8".into()
        )));
        assert_eq!(w.len(), 5); // LFE and other apps' ports are not linked
        let p = params(&StreamSettings::default());
        assert!(p.contains("\"g_game_l:Mult\" 1.000000") && p.contains("\"g_mic:Mult\" 0.000000"));
    }
}
