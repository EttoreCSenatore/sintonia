use anyhow::{Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use sintonia_ipc::{CallAction, Channel, Request, Response, Setting, State, call};

#[derive(Parser)]
#[command(
    name = "sintonia",
    version,
    about = "Control your SteelSeries Arctis Nova 7 on Linux"
)]
struct Cli {
    /// Print raw JSON instead of text.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Battery, ChatMix, channels and streams (default).
    Status,
    /// Talk to the headset directly, without the daemon.
    Probe,
    /// Hearing your own voice: off, low, medium, high.
    Sidetone { level: Level },
    /// Hardware mic gain, 0-7.
    MicVolume { level: u8 },
    /// Mic mute light: off, low, medium, high.
    MicLed { level: Level },
    /// Volume limiter: on/off.
    Limiter { state: OnOff },
    /// Minutes of silence before the headset turns off (0 = never).
    AutoOff { minutes: u8 },
    /// Turn Bluetooth on together with the headset: on/off.
    BtOnPower { state: OnOff },
    /// Game audio during Bluetooth calls.
    BtCall { action: Call },
    /// On-device 10-band EQ: 10 gains in dB (-10..10), or a preset name.
    Eq {
        #[arg(allow_hyphen_values = true, num_args = 1..=10)]
        values: Vec<String>,
    },
    /// Channel volume in percent (0-150).
    Volume { channel: Ch, percent: u8 },
    /// Mute or unmute a channel.
    Mute { channel: Ch, state: OnOff },
    /// Send an app (name/binary substring) to a channel from now on.
    Route { pattern: String, channel: Ch },
    /// Forget a routing rule.
    Unroute { pattern: String },
    /// Move a playing stream (index from `status`) to a channel now.
    Move { index: u32, channel: Ch },
}

#[derive(Clone, Copy, ValueEnum)]
enum Level {
    Off,
    Low,
    Medium,
    High,
}
#[derive(Clone, Copy, ValueEnum)]
enum OnOff {
    On,
    Off,
}
#[derive(Clone, Copy, ValueEnum)]
enum Call {
    Nothing,
    Lower,
    Mute,
}
#[derive(Clone, Copy, ValueEnum)]
enum Ch {
    Game,
    Chat,
    Media,
    Aux,
}

impl From<Ch> for Channel {
    fn from(c: Ch) -> Self {
        match c {
            Ch::Game => Channel::Game,
            Ch::Chat => Channel::Chat,
            Ch::Media => Channel::Media,
            Ch::Aux => Channel::Aux,
        }
    }
}

/// Client-side EQ presets (from SteelSeries GG / HeadsetControl).
const PRESETS: &[(&str, [f32; 10])] = &[
    ("flat", [0.0; 10]),
    (
        "bass",
        [3.5, 5.5, 4.0, 1.0, -1.5, -1.5, -1.0, -1.0, -1.0, -1.0],
    ),
    (
        "focus",
        [-5.0, -3.5, -1.0, -3.5, -2.5, 4.0, 6.0, -3.5, 0.0, 0.0],
    ),
    (
        "smiley",
        [3.0, 3.5, 1.5, -1.5, -4.0, -4.0, -2.5, 1.5, 3.0, 4.0],
    ),
];

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let on = |s: OnOff| matches!(s, OnOff::On);
    let request = match cli.cmd.unwrap_or(Cmd::Status) {
        Cmd::Status => Request::GetState,
        Cmd::Probe => return probe(cli.json),
        Cmd::Sidetone { level } => set(Setting::Sidetone(level as u8)),
        Cmd::MicVolume { level } => set(Setting::MicVolume(level)),
        Cmd::MicLed { level } => set(Setting::MicLedBrightness(level as u8)),
        Cmd::Limiter { state } => set(Setting::VolumeLimiter(on(state))),
        Cmd::AutoOff { minutes } => set(Setting::AutoOff(minutes)),
        Cmd::BtOnPower { state } => set(Setting::BluetoothOnPower(on(state))),
        Cmd::BtCall { action } => set(Setting::BluetoothCallAction(match action {
            Call::Nothing => CallAction::Nothing,
            Call::Lower => CallAction::LowerVolume,
            Call::Mute => CallAction::MuteGame,
        })),
        Cmd::Eq { values } => set(Setting::Equalizer(parse_eq(&values)?)),
        Cmd::Volume { channel, percent } => Request::SetVolume {
            channel: channel.into(),
            volume: percent,
        },
        Cmd::Mute { channel, state } => Request::SetMute {
            channel: channel.into(),
            mute: on(state),
        },
        Cmd::Route { pattern, channel } => Request::AddRoute {
            pattern,
            channel: channel.into(),
        },
        Cmd::Unroute { pattern } => Request::RemoveRoute { pattern },
        Cmd::Move { index, channel } => Request::MoveStream {
            index,
            channel: channel.into(),
        },
    };
    match call(&request)? {
        Response::Ok => Ok(()),
        Response::Error { message } => bail!(message),
        Response::State(state) if cli.json => {
            println!("{}", serde_json::to_string_pretty(&state)?);
            Ok(())
        }
        Response::State(state) => {
            print_state(&state);
            Ok(())
        }
    }
}

fn set(setting: Setting) -> Request {
    Request::Set { setting }
}

fn parse_eq(values: &[String]) -> Result<[f32; 10]> {
    if let [name] = values
        && let Some((_, g)) = PRESETS.iter().find(|(n, _)| n.eq_ignore_ascii_case(name))
    {
        return Ok(*g);
    }
    if values.len() != 10 {
        let names: Vec<_> = PRESETS.iter().map(|(n, _)| *n).collect();
        bail!("give 10 gains in dB or a preset: {}", names.join(", "));
    }
    let mut out = [0.0; 10];
    for (o, v) in out.iter_mut().zip(values) {
        *o = v.parse()?;
    }
    Ok(out)
}

fn probe(json: bool) -> Result<()> {
    let mut h = sintonia_device::Headset::open_first()?;
    let s = h.status()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&s)?);
    } else {
        println!("{} ({})", h.info.model.name, h.info.hidraw.display());
        print_status(&s);
    }
    Ok(())
}

fn print_status(s: &sintonia_ipc::Status) {
    if !s.connected {
        println!("Headset:  off or out of range (dongle connected)");
        return;
    }
    println!(
        "Battery:  {}%{}",
        s.battery,
        if s.charging { " (charging)" } else { "" }
    );
    println!(
        "ChatMix:  game {}%  chat {}%",
        s.chatmix_game, s.chatmix_chat
    );
}

fn print_state(st: &State) {
    match (&st.device, &st.status) {
        (Some(d), Some(s)) => {
            println!("{d}");
            print_status(s);
        }
        (Some(d), None) => println!("{d} (waiting for status)"),
        _ => println!("Headset dongle not found"),
    }
    if let Some(e) = &st.audio_error {
        println!("\nAudio:    {e}");
    }
    if !st.channels.is_empty() {
        println!("\nChannel  Volume  Wheel  Mute");
        for (ch, c) in &st.channels {
            println!(
                "{:<8} {:>5}%  {:>4}%  {}",
                ch.title(),
                c.volume,
                c.wheel,
                if c.mute { "yes" } else { "" }
            );
        }
    }
    if !st.streams.is_empty() {
        println!("\nStreams");
        for s in &st.streams {
            let ch = s.channel.map(|c| c.title()).unwrap_or("(not in Sintonia)");
            println!("  #{:<5} {:<28} -> {ch}", s.index, s.app);
        }
    }
    if !st.settings.is_empty() {
        println!("\nSaved headset settings");
        for s in &st.settings {
            println!("  {s:?}");
        }
    }
}
