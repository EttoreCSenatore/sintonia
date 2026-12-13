//! SteelSeries Arctis Nova 7 family: USB HID protocol over Linux hidraw.
//!
//! Protocol notes (see docs/PROTOCOL.md): every command is a 64-byte
//! output report on HID interface 3 (usage page 0xffc0). The first byte
//! written to hidraw is the report number (0 = unnumbered), so command
//! bytes follow it. Most settings are write-only; the device only reports
//! status (battery, connection, ChatMix wheel) via command 0xb0.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const VENDOR_ID: u16 = 0x1038;
pub const CONTROL_INTERFACE: u8 = 3;
pub const EVENT_INTERFACE: u8 = 5;
const MSG_SIZE: usize = 64;

/// How a model reports battery in byte 2 of the 0xb0 status reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatteryScale {
    /// 0..=4 steps (older firmware).
    Discrete,
    /// 0..=100 percent.
    Percent,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Model {
    pub product_id: u16,
    pub name: &'static str,
    pub battery: BatteryScale,
}

/// Product IDs handled by the Nova 7 protocol (from HeadsetControl).
pub const MODELS: &[Model] = &[
    Model {
        product_id: 0x2202,
        name: "Arctis Nova 7",
        battery: BatteryScale::Discrete,
    },
    Model {
        product_id: 0x22a1,
        name: "Arctis Nova 7",
        battery: BatteryScale::Percent,
    },
    Model {
        product_id: 0x227e,
        name: "Arctis Nova 7 Wireless Gen 2",
        battery: BatteryScale::Percent,
    },
    Model {
        product_id: 0x2206,
        name: "Arctis Nova 7x",
        battery: BatteryScale::Discrete,
    },
    Model {
        product_id: 0x2258,
        name: "Arctis Nova 7x v2",
        battery: BatteryScale::Percent,
    },
    Model {
        product_id: 0x229e,
        name: "Arctis Nova 7x v2",
        battery: BatteryScale::Percent,
    },
    Model {
        product_id: 0x22ad,
        name: "Arctis Nova 7x v2",
        battery: BatteryScale::Percent,
    },
    Model {
        product_id: 0x223a,
        name: "Arctis Nova 7 Diablo IV",
        battery: BatteryScale::Discrete,
    },
    Model {
        product_id: 0x22a9,
        name: "Arctis Nova 7 Diablo IV",
        battery: BatteryScale::Percent,
    },
    Model {
        product_id: 0x227a,
        name: "Arctis Nova 7 WoW Edition",
        battery: BatteryScale::Discrete,
    },
    Model {
        product_id: 0x22a4,
        name: "Arctis Nova 7X",
        battery: BatteryScale::Discrete,
    },
    Model {
        product_id: 0x22a5,
        name: "Arctis Nova 7X",
        battery: BatteryScale::Percent,
    },
];

pub fn model_for(product_id: u16) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.product_id == product_id)
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no supported headset found (is the USB dongle plugged in?)")]
    NotFound,
    #[error("permission denied on {0}: install dist/70-sintonia.rules (see README)")]
    Permission(PathBuf),
    #[error("value out of range: {0}")]
    Range(&'static str),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// The hidraw nodes of a supported headset.
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    /// Control interface (3): commands and status replies.
    pub hidraw: PathBuf,
    /// Event interface (5): the headset pushes ChatMix wheel changes here.
    pub events: Option<PathBuf>,
    pub model: Model,
}

/// Scan /sys/class/hidraw for a supported headset.
pub fn find() -> Result<DeviceInfo> {
    find_in(Path::new("/sys/class/hidraw"))
}

fn find_in(sys: &Path) -> Result<DeviceInfo> {
    let mut entries: Vec<_> = fs::read_dir(sys)?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    // (USB device path, interface number, /dev node, model)
    let mut nodes = Vec::new();
    for entry in entries {
        let dev = entry.path().join("device");
        let Ok(uevent) = fs::read_to_string(dev.join("uevent")) else {
            continue;
        };
        let Some((vid, pid)) = parse_hid_id(&uevent) else {
            continue;
        };
        if vid != VENDOR_ID {
            continue;
        }
        let Some(model) = model_for(pid) else {
            continue;
        };
        // .../usb1/1-4/1-4:1.3/0003:1038:22A1.0004 -> interface dir "1-4:1.3"
        let real = fs::canonicalize(&dev).unwrap_or(dev);
        let Some(iface_dir) = real.parent() else {
            continue;
        };
        let iface = iface_dir
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.rsplit('.').next())
            .and_then(|n| n.parse::<u8>().ok());
        if let (Some(iface), Some(usb)) = (iface, iface_dir.parent()) {
            nodes.push((
                usb.to_path_buf(),
                iface,
                Path::new("/dev").join(entry.file_name()),
                *model,
            ));
        }
    }
    let (usb, _, hidraw, model) = nodes
        .iter()
        .find(|n| n.1 == CONTROL_INTERFACE)
        .cloned()
        .ok_or(Error::NotFound)?;
    let events = nodes
        .iter()
        .find(|n| n.0 == usb && n.1 == EVENT_INTERFACE)
        .map(|n| n.2.clone());
    Ok(DeviceInfo {
        hidraw,
        events,
        model,
    })
}

/// Parse `HID_ID=0003:00001038:000022A1` from a uevent file.
fn parse_hid_id(uevent: &str) -> Option<(u16, u16)> {
    let line = uevent.lines().find_map(|l| l.strip_prefix("HID_ID="))?;
    let mut parts = line.split(':').skip(1);
    let vid = u32::from_str_radix(parts.next()?, 16).ok()?;
    let pid = u32::from_str_radix(parts.next()?, 16).ok()?;
    Some((vid as u16, pid as u16))
}

/// Status reported by command 0xb0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// Headset reachable by the dongle.
    pub connected: bool,
    pub charging: bool,
    /// Battery level 0..=100.
    pub battery: u8,
    /// ChatMix wheel: game volume 0..=100 (100 when centred or turned to game).
    pub chatmix_game: u8,
    /// ChatMix wheel: chat volume 0..=100 (100 when centred or turned to chat).
    pub chatmix_chat: u8,
}

/// Status byte 3: 0 = headset off/out of range, 1/2 = charging, 3 = on battery.
pub fn parse_status(model: &Model, data: &[u8]) -> Option<Status> {
    if data.len() < 6 || data[0] != 0xb0 {
        return None;
    }
    let battery = match model.battery {
        BatteryScale::Discrete => (data[2].min(4) as u16 * 25) as u8,
        BatteryScale::Percent => data[2].min(100),
    };
    Some(Status {
        connected: data[3] != 0,
        charging: matches!(data[3], 1 | 2),
        battery,
        chatmix_game: data[4].min(100),
        chatmix_chat: data[5].min(100),
    })
}

/// Settings the headset accepts. They cannot be read back, so the daemon
/// stores them and re-applies them when the headset reconnects.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "setting", content = "value", rename_all = "snake_case")]
pub enum Setting {
    /// Hearing your own voice: 0 = off .. 3 = high.
    Sidetone(u8),
    /// Hardware mic gain: 0..=7.
    MicVolume(u8),
    /// Mic mute LED brightness: 0 = off .. 3 = max.
    MicLedBrightness(u8),
    VolumeLimiter(bool),
    /// Minutes of silence before the headset turns off; 0 = never.
    AutoOff(u8),
    /// Turn on Bluetooth when the headset powers on.
    BluetoothOnPower(bool),
    /// What happens to game audio during a Bluetooth call.
    BluetoothCallAction(CallAction),
    /// On-device 10-band EQ, gain in dB per band, -10.0..=10.0 (rounded to 1 dB).
    Equalizer([f32; 10]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallAction {
    Nothing = 0,
    LowerVolume = 1,
    MuteGame = 2,
}

/// On-device EQ band centre frequencies (Hz), as shown by SteelSeries GG.
pub const EQ_BANDS_HZ: [u32; 10] = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

/// Encode one setting into command packets (without the report-number byte).
pub fn encode(setting: &Setting) -> Result<Vec<Vec<u8>>> {
    fn check(v: u8, max: u8, what: &'static str) -> Result<u8> {
        if v > max {
            Err(Error::Range(what))
        } else {
            Ok(v)
        }
    }
    let save = vec![0x06, 0x09];
    Ok(match *setting {
        Setting::Sidetone(v) => vec![vec![0x39, check(v, 3, "sidetone 0..=3")?]],
        Setting::MicVolume(v) => vec![vec![0x37, check(v, 7, "mic volume 0..=7")?]],
        Setting::MicLedBrightness(v) => vec![vec![0xae, check(v, 3, "mic LED 0..=3")?]],
        Setting::VolumeLimiter(on) => vec![vec![0x3a, on as u8]],
        Setting::AutoOff(min) => vec![vec![0xa3, min]],
        Setting::BluetoothOnPower(on) => vec![vec![0xb2, on as u8], save],
        Setting::BluetoothCallAction(a) => vec![vec![0xb3, a as u8]],
        Setting::Equalizer(gains) => {
            let mut p = vec![0x33];
            for g in gains {
                if !(-10.0..=10.0).contains(&g) {
                    return Err(Error::Range("equalizer gain -10..=10 dB"));
                }
                // 0x14 = 0 dB, one step per dB (as HeadsetControl encodes it;
                // finer steps are not confirmed on hardware yet).
                p.push((0x14 as f32 + g.round()) as u8);
            }
            p.push(0x00);
            vec![p]
        }
    })
}

/// An open control interface.
pub struct Headset {
    pub info: DeviceInfo,
    file: File,
}

impl Headset {
    pub fn open(info: DeviceInfo) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&info.hidraw)
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::PermissionDenied => Error::Permission(info.hidraw.clone()),
                _ => Error::Io(e),
            })?;
        Ok(Self { info, file })
    }

    pub fn open_first() -> Result<Self> {
        Self::open(find()?)
    }

    /// A second handle for a blocking reader thread.
    pub fn reader(&self) -> Result<HeadsetReader> {
        Ok(HeadsetReader {
            file: self.file.try_clone()?,
            model: self.info.model,
        })
    }

    /// Reader for the event interface (wheel changes), if the headset has one.
    pub fn event_reader(&self) -> Result<Option<HeadsetReader>> {
        let Some(path) = &self.info.events else {
            return Ok(None);
        };
        let file = File::open(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::PermissionDenied => Error::Permission(path.clone()),
            _ => Error::Io(e),
        })?;
        Ok(Some(HeadsetReader {
            file,
            model: self.info.model,
        }))
    }

    pub fn send(&mut self, command: &[u8]) -> Result<()> {
        let mut buf = [0u8; MSG_SIZE];
        // buf[0] stays 0: the hidraw report number for an unnumbered report.
        buf[1..=command.len()].copy_from_slice(command);
        self.file.write_all(&buf)?;
        Ok(())
    }

    pub fn request_status(&mut self) -> Result<()> {
        self.send(&[0xb0])
    }

    pub fn apply(&mut self, setting: &Setting) -> Result<()> {
        for packet in encode(setting)? {
            self.send(&packet)?;
        }
        Ok(())
    }

    /// Request and wait for one status reply (for one-shot CLI use).
    pub fn status(&mut self) -> Result<Status> {
        let mut reader = self.reader()?;
        self.request_status()?;
        for _ in 0..16 {
            if let Report::Status(s) = reader.next_report()? {
                return Ok(s);
            }
        }
        Err(Error::Io(std::io::Error::other("no status reply")))
    }
}

/// Reports coming from the headset.
#[derive(Debug, Clone, PartialEq)]
pub enum Report {
    Status(Status),
    /// Pushed by the headset when the wheel moves: `45 game chat`.
    ChatMix {
        game: u8,
        chat: u8,
    },
    Other(Vec<u8>),
}

pub struct HeadsetReader {
    file: File,
    model: Model,
}

impl HeadsetReader {
    /// Blocks until the next input report. Errors when the dongle is unplugged.
    pub fn next_report(&mut self) -> Result<Report> {
        let mut buf = [0u8; 128];
        let n = self.file.read(&mut buf)?;
        if n == 0 {
            return Err(Error::Io(std::io::ErrorKind::UnexpectedEof.into()));
        }
        Ok(parse_report(&self.model, &buf[..n]))
    }
}

/// Decode an input report from either interface.
pub fn parse_report(model: &Model, data: &[u8]) -> Report {
    match data {
        [0x45, game, chat, ..] => Report::ChatMix {
            game: (*game).min(100),
            chat: (*chat).min(100),
        },
        _ => match parse_status(model, data) {
            Some(s) => Report::Status(s),
            None => Report::Other(data.to_vec()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOVA7: Model = Model {
        product_id: 0x22a1,
        name: "Arctis Nova 7",
        battery: BatteryScale::Percent,
    };

    #[test]
    fn parses_real_status_reply() {
        // Captured from a Nova 7 (22a1), headset on, wheel centred.
        let raw = [0xb0, 0x03, 0x64, 0x03, 0x64, 0x64, 0, 0, 0, 0x01];
        let s = parse_status(&NOVA7, &raw).unwrap();
        assert_eq!(
            s,
            Status {
                connected: true,
                charging: false,
                battery: 100,
                chatmix_game: 100,
                chatmix_chat: 100
            }
        );
    }

    #[test]
    fn discrete_battery_scales_to_percent() {
        let m = Model {
            battery: BatteryScale::Discrete,
            ..NOVA7
        };
        let s = parse_status(&m, &[0xb0, 0, 2, 1, 100, 40]).unwrap();
        assert_eq!((s.battery, s.charging, s.chatmix_chat), (50, true, 40));
    }

    #[test]
    fn rejects_other_reports() {
        assert!(parse_status(&NOVA7, &[0x20, 7, 0, 0, 0, 0]).is_none());
    }

    #[test]
    fn parses_pushed_wheel_events() {
        // Captured from interface 5 while turning the wheel towards chat.
        assert_eq!(
            parse_report(&NOVA7, &[0x45, 0x2a, 0x64, 0]),
            Report::ChatMix {
                game: 42,
                chat: 100
            }
        );
        assert!(matches!(
            parse_report(&NOVA7, &[0xb0, 3, 100, 1, 100, 100]),
            Report::Status(_)
        ));
    }

    #[test]
    fn hid_id_parsing() {
        assert_eq!(
            parse_hid_id("DRIVER=x\nHID_ID=0003:00001038:000022A1\n"),
            Some((0x1038, 0x22a1))
        );
    }

    #[test]
    fn encodes_settings() {
        assert_eq!(encode(&Setting::Sidetone(2)).unwrap(), vec![vec![0x39, 2]]);
        assert!(encode(&Setting::Sidetone(4)).is_err());
        assert_eq!(
            encode(&Setting::BluetoothOnPower(true)).unwrap(),
            vec![vec![0xb2, 1], vec![0x06, 0x09]]
        );
        let eq = encode(&Setting::Equalizer([
            0.0, 10.0, -10.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0, -0.5,
        ]))
        .unwrap();
        assert_eq!(
            eq[0],
            vec![
                0x33, 0x14, 0x1e, 0x0a, 0x16, 0x14, 0x14, 0x14, 0x14, 0x14, 0x13, 0x00
            ]
        );
    }
}
