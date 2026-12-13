//! "Sintonia Mic": the headset microphone with voice processing.
//!
//! Two PipeWire client processes, linked by Sintonia:
//!
//! 1. `clean`: the echo-cancel module with WebRTC (noise suppression,
//!    keyboard-click suppression, auto gain, high-pass). It reads the
//!    headset mic and outputs a stream, `sintonia_mic_clean`. Its far-end
//!    reference input is left unconnected: with a headset there is no
//!    speaker echo to cancel. WebRTC options are fixed at start, so this
//!    stage restarts when they change.
//! 2. `chain`: a filter-chain whose output is the "Sintonia Mic" source apps
//!    record from: gain and the 10-band EQ, all live params.
//!    It never restarts for a settings change, so apps keep their mic.

use std::process::{Child, Command};
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use sintonia_ipc::{ChannelEq, MicSettings};

use super::{CONF_HEADER, HEADSET_SINK_HINT, eq_graph, eq_params, pactl_json, q, set_props};

use sintonia_ipc::mic::{MIC_CLEAN as CLEAN_OUT, MIC_SOURCE};

const CHAIN_IN: &str = "sintonia_mic_in";

/// Name of the headset's ALSA microphone source, if PipeWire has it.
pub fn find_headset_source() -> Result<Option<String>> {
    Ok(pactl_json("sources")?
        .iter()
        .filter_map(|s| s["name"].as_str())
        .find(|n| n.starts_with("alsa_input.") && n.contains(HEADSET_SINK_HINT))
        .map(str::to_owned))
}

fn clean_conf(source: &str, s: &MicSettings) -> String {
    let [ns, transient, agc, hpf] = s.webrtc();
    format!(
        r#"{CONF_HEADER}
  {{ name = libpipewire-module-echo-cancel
    args = {{
      library.name = aec/libspa-aec-webrtc
      monitor.mode = false
      audio.channels = 1
      audio.position = [ MONO ]
      aec.args = {{
        webrtc.noise_suppression = {ns}
        webrtc.transient_suppression = {transient}
        webrtc.gain_control = {agc}
        webrtc.high_pass_filter = {hpf}
      }}
      capture.props = {{
        node.name = "sintonia_mic_capture"
        node.description = "Sintonia Mic input"
        application.name = Sintonia
        target.object = {source}
        node.passive = true
        node.latency = 1024/48000
        node.dont-reconnect = true
        node.dont-fallback = true
      }}
      sink.props = {{
        node.name = "sintonia_mic_ref"
        media.class = "Stream/Input/Audio"
        node.autoconnect = false
      }}
      # The far-end path (reference in, its playback out) is unused with a
      # headset; left unconnected so it never shows up as a playing app.
      playback.props = {{
        node.name = "sintonia_mic_ref_out"
        node.autoconnect = false
      }}
      source.props = {{
        node.name = {out}
        media.class = "Stream/Output/Audio"
        node.autoconnect = false
        node.latency = 1024/48000
      }}
    }}
  }}
]
"#,
        source = q(source),
        out = q(CLEAN_OUT),
    )
}

fn chain_conf(s: &MicSettings, eq: &ChannelEq) -> String {
    let (nodes, links) = eq_graph(eq, s.gain_db, "", None);
    format!(
        r#"{CONF_HEADER}
  {{ name = libpipewire-module-filter-chain
    args = {{
      node.description = "Sintonia Mic"
      media.name = "Sintonia Mic"
      filter.graph = {{
        nodes = [
{nodes}        ]
        links = [
{links}        ]
      }}
      audio.channels = 1
      audio.position = [ MONO ]
      capture.props = {{
        node.name = {input}
        node.description = "Sintonia Mic processing"
        node.autoconnect = false
        # Passive: the chain (and the headset mic behind it) only runs while
        # an app records "Sintonia Mic".
        node.passive = true
        node.latency = 1024/48000
      }}
      playback.props = {{
        node.name = {source}
        node.description = "Sintonia Mic"
        media.class = Audio/Source
        device.icon-name = audio-input-microphone
      }}
    }}
  }}
]
"#,
        input = q(CHAIN_IN),
        source = q(MIC_SOURCE),
    )
}

/// The running mic processing. Dropping it removes "Sintonia Mic".
pub struct MicChain {
    clean: Child,
    chain: Child,
    /// The headset mic it reads.
    pub source: String,
    webrtc: [bool; 4],
    /// Something records "Sintonia Mic": only then is stage 1 linked to
    /// stage 2. Unlinked, the headset mic and WebRTC stay idle (no CPU).
    wanted: bool,
}

impl MicChain {
    pub fn start(source: &str, s: &MicSettings, eq: &ChannelEq) -> Result<Self> {
        let chain = super::spawn_pipewire("mic.conf", &chain_conf(s, eq))?;
        let clean = super::spawn_pipewire("mic-clean.conf", &clean_conf(source, s))?;
        let me = Self {
            clean,
            chain,
            source: source.to_owned(),
            webrtc: s.webrtc(),
            wanted: false,
        };
        me.wait_ports()?;
        Ok(me)
    }

    /// Apply new settings: live, except WebRTC options (restart stage 1).
    pub fn update(&mut self, s: &MicSettings, eq: &ChannelEq) -> Result<()> {
        if s.webrtc() != self.webrtc {
            let _ = self.clean.kill();
            let _ = self.clean.wait();
            self.clean = super::spawn_pipewire("mic-clean.conf", &clean_conf(&self.source, s))?;
            self.webrtc = s.webrtc();
            self.wait_ports()?;
            if self.wanted {
                self.link()?;
            }
        }
        let params = eq_params(eq, s.gain_db, "");
        set_props(&params, || super::node_id("source-outputs", CHAIN_IN))
    }

    /// Both stages alive, and linked if wanted (relinks if the link went away).
    pub fn healthy(&mut self) -> bool {
        let alive = |c: &mut Child| matches!(c.try_wait(), Ok(None));
        alive(&mut self.clean)
            && alive(&mut self.chain)
            && (!self.wanted || linked() || self.link().is_ok())
    }

    /// Run the processing only while something records "Sintonia Mic".
    pub fn demand(&mut self, wanted: bool) -> Result<()> {
        self.wanted = wanted;
        match (wanted, linked()) {
            (true, false) => self.link(),
            (false, true) => {
                let out = format!("{CLEAN_OUT}:output_MONO");
                let inp = format!("{CHAIN_IN}:input_MONO");
                Command::new("pw-link")
                    .args(["-d", &out, &inp])
                    .output()
                    .context("running pw-link")?;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Wait until both stages' ports exist.
    fn wait_ports(&self) -> Result<()> {
        let (out, inp) = (
            format!("{CLEAN_OUT}:output_MONO"),
            format!("{CHAIN_IN}:input_MONO"),
        );
        for _ in 0..50 {
            if pw_link(&["-o"])?.lines().any(|l| l == out)
                && pw_link(&["-i"])?.lines().any(|l| l == inp)
            {
                return Ok(());
            }
            sleep(Duration::from_millis(100));
        }
        bail!("Sintonia Mic: the processing stages did not appear in PipeWire")
    }

    /// Wait for both stages' ports, then connect stage 1 to stage 2.
    fn link(&mut self) -> Result<()> {
        let (out, inp) = (
            format!("{CLEAN_OUT}:output_MONO"),
            format!("{CHAIN_IN}:input_MONO"),
        );
        for _ in 0..50 {
            let o = pw_link(&["-o"])?;
            let i = pw_link(&["-i"])?;
            if o.lines().any(|l| l == out) && i.lines().any(|l| l == inp) {
                if linked() {
                    return Ok(());
                }
                let r = Command::new("pw-link")
                    .args([&out, &inp])
                    .output()
                    .context("running pw-link")?;
                if r.status.success() || linked() {
                    return Ok(());
                }
            }
            sleep(Duration::from_millis(100));
        }
        bail!("Sintonia Mic: could not connect the noise reduction stage")
    }
}

fn pw_link(args: &[&str]) -> Result<String> {
    let out = Command::new("pw-link")
        .args(args)
        .output()
        .context("running pw-link")?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Is stage 1's output connected to stage 2's input?
fn linked() -> bool {
    let Ok(list) = pw_link(&["-l"]) else {
        return false;
    };
    let mut in_clean = false;
    for line in list.lines() {
        if !line.starts_with(' ') {
            in_clean = line == format!("{CLEAN_OUT}:output_MONO");
        } else if in_clean && line.trim() == format!("|-> {CHAIN_IN}:input_MONO") {
            return true;
        }
    }
    false
}

impl Drop for MicChain {
    fn drop(&mut self) {
        for c in [&mut self.clean, &mut self.chain] {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_graph() {
        let s = MicSettings {
            gain_db: 6.0,
            auto_gain: false,
            ..Default::default()
        };
        let conf = chain_conf(&s, &ChannelEq::default());
        assert!(conf.contains("\"Mult\" = 1.995262")); // +6 dB gain
        assert_eq!(conf.matches("label = bq_").count(), 60);
        assert!(conf.contains("media.class = Audio/Source"));
        let clean = clean_conf("alsa_input.x", &s);
        assert!(clean.contains("webrtc.noise_suppression = true"));
        assert!(clean.contains("webrtc.gain_control = false"));
        assert!(
            clean
                .contains("node.name = \"sintonia_mic_ref_out\"\n        node.autoconnect = false")
        );
    }
}
