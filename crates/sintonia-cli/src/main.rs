use anyhow::{Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use sintonia_ipc::{
    Band, CallAction, Channel, ChannelEq, EQ_PRESETS as PRESETS, FilterKind, LevelPatch, MicPatch,
    MicSettings, Request, Response, Setting, State, StreamPatch, call, eq::builtin_presets,
};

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
    /// Parametric EQ of a channel, or of the processed mic (runs in PipeWire).
    Ceq {
        channel: EqTarget,
        #[command(subcommand)]
        action: Option<CeqAction>,
    },
    /// Start the service and tray icon at login: show, on or off.
    Autostart { state: Option<OnOff> },
    /// Virtual 7.1 surround on the Game channel: on/off.
    Surround { state: OnOff },
    /// Streamer mode: the "Sintonia Stream" mix for OBS.
    Stream {
        #[command(subcommand)]
        action: Option<StreamAction>,
    },
    /// Microphone processing ("Sintonia Mic"): show, or change a setting.
    Mic {
        #[command(subcommand)]
        action: Option<MicAction>,
    },
}

#[derive(Subcommand)]
enum MicAction {
    /// Show the mic settings (default).
    Show,
    /// Provide "Sintonia Mic" and make it the default input.
    On,
    /// Stop it; apps go back to the plain headset mic.
    Off,
    /// Noise reduction (fans, traffic, hum).
    Noise { state: OnOff },
    /// Keyboard and mouse click suppression.
    Keyboard { state: OnOff },
    /// Automatic gain: keep your voice at a steady level.
    Agc { state: OnOff },
    /// Cut low rumble.
    HighPass { state: OnOff },
    /// Output gain in dB (-12..24).
    #[command(allow_negative_numbers = true)]
    Gain { db: f32 },
}

#[derive(Subcommand)]
enum StreamAction {
    /// Show the stream mix (default).
    Show,
    /// Provide the "Sintonia Stream" source.
    On,
    Off,
    /// Stream volume of a channel or the mic, 0-150.
    Volume {
        source: EqTarget,
        percent: u8,
    },
    /// Mute a channel or the mic in the stream only.
    Mute {
        source: EqTarget,
        state: OnOff,
    },
}

/// A channel, or the mic.
#[derive(Clone, Copy, ValueEnum)]
enum EqTarget {
    Game,
    Chat,
    Media,
    Aux,
    Mic,
}

impl EqTarget {
    fn channel(self) -> Option<Channel> {
        match self {
            EqTarget::Game => Some(Channel::Game),
            EqTarget::Chat => Some(Channel::Chat),
            EqTarget::Media => Some(Channel::Media),
            EqTarget::Aux => Some(Channel::Aux),
            EqTarget::Mic => None,
        }
    }
}

#[derive(Subcommand)]
enum CeqAction {
    /// Show the bands (default).
    Show,
    On,
    Off,
    /// Load a built-in or saved preset (quote names with spaces).
    Preset {
        name: String,
    },
    /// List built-in and saved presets.
    Presets,
    /// Load an AutoEq / Equalizer APO ParametricEQ.txt file.
    Import {
        file: std::path::PathBuf,
    },
    /// Print the EQ in AutoEq / Equalizer APO format.
    Export,
    /// Set one band: number 1-10, type, frequency Hz, gain dB, Q.
    #[command(allow_negative_numbers = true)]
    Band {
        n: usize,
        kind: Kind,
        freq: f32,
        gain: f32,
        q: f32,
    },
    /// Turn one band off.
    BandOff {
        n: usize,
    },
    /// Gain before the filters, in dB.
    Preamp {
        #[arg(allow_hyphen_values = true)]
        db: f32,
    },
    /// Save the current EQ as a named preset.
    Save {
        name: String,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Kind {
    Peak,
    LowShelf,
    HighShelf,
    LowPass,
    HighPass,
    Notch,
}

impl From<Kind> for FilterKind {
    fn from(k: Kind) -> Self {
        match k {
            Kind::Peak => FilterKind::Peaking,
            Kind::LowShelf => FilterKind::LowShelf,
            Kind::HighShelf => FilterKind::HighShelf,
            Kind::LowPass => FilterKind::LowPass,
            Kind::HighPass => FilterKind::HighPass,
            Kind::Notch => FilterKind::Notch,
        }
    }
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

unsafe extern "C" {
    fn signal(sig: i32, handler: usize) -> usize;
}

fn main() {
    // Exit quietly when piped into `head` instead of panicking on EPIPE.
    // SAFETY: restoring the default SIGPIPE action (13 = SIGPIPE, 0 = SIG_DFL).
    unsafe {
        signal(13, 0);
    }
    if let Err(e) = run() {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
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
        Cmd::Ceq { channel, action } => {
            return ceq(channel.channel(), action.unwrap_or(CeqAction::Show));
        }
        Cmd::Mic { action } => return mic(action.unwrap_or(MicAction::Show)),
        Cmd::Surround { state } => Request::SetSurround { on: on(state) },
        Cmd::Autostart { state } => {
            if let Some(state) = state {
                let hidden = get_state().map(|s| s.app.start_hidden).unwrap_or(true);
                sintonia_ipc::autostart::set(on(state), hidden)?;
            }
            let now = sintonia_ipc::autostart::is_enabled();
            println!("Start with the system: {}", if now { "on" } else { "off" });
            return Ok(());
        }
        Cmd::Stream { action } => return stream(action.unwrap_or(StreamAction::Show)),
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

fn on(s: OnOff) -> bool {
    matches!(s, OnOff::On)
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
        let names: Vec<_> = PRESETS.iter().map(|(n, _)| n.to_lowercase()).collect();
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
    println!(
        "\nSurround: {}",
        match (st.surround, st.surround_available) {
            (true, _) => "on (Game is virtual 7.1)",
            (false, true) => "off",
            (false, false) => "off (needs libmysofa)",
        }
    );
    print_mic(st);
    print_stream(st);
    if !st.settings.is_empty() {
        println!("\nSaved headset settings");
        for s in &st.settings {
            println!("  {s:?}");
        }
    }
}

fn get_state() -> Result<State> {
    match call(&Request::GetState)? {
        Response::State(s) => Ok(s),
        Response::Error { message } => bail!(message),
        Response::Ok => bail!("unexpected reply"),
    }
}

/// `channel` None is the mic.
fn ceq(channel: Option<Channel>, action: CeqAction) -> Result<()> {
    let state = get_state()?;
    let mut eq = match channel {
        Some(ch) => state
            .eq
            .iter()
            .find(|(c, _)| *c == ch)
            .map(|(_, e)| e.clone())
            .unwrap_or_default(),
        None => state.mic_eq.clone(),
    };
    let title = channel.map_or("Mic", |c| c.title());
    let band = |n: usize| -> Result<usize> {
        if (1..=sintonia_ipc::eq::BAND_COUNT).contains(&n) {
            Ok(n - 1)
        } else {
            bail!("band must be 1-10")
        }
    };
    match action {
        CeqAction::Show => {
            print_eq(title, &eq);
            return Ok(());
        }
        CeqAction::Export => {
            print!("{}", eq.to_autoeq());
            return Ok(());
        }
        CeqAction::Presets => {
            for (name, _) in builtin_presets() {
                println!("{name}");
            }
            for (name, _) in &state.eq_presets {
                println!("{name} (saved)");
            }
            return Ok(());
        }
        CeqAction::Save { name } => return send(Request::SaveEqPreset { name, eq }),
        CeqAction::On => eq.enabled = true,
        CeqAction::Off => eq.enabled = false,
        CeqAction::Preset { name } => {
            let found = builtin_presets()
                .into_iter()
                .map(|(n, e)| (n.to_owned(), e))
                .chain(state.eq_presets.iter().cloned())
                .find(|(n, _)| n.eq_ignore_ascii_case(&name));
            let Some((_, preset)) = found else {
                bail!("no preset named {name:?}; see `sintonia ceq <channel> presets`")
            };
            eq = preset;
        }
        CeqAction::Import { file } => {
            eq = ChannelEq::from_autoeq(&std::fs::read_to_string(&file)?)
                .map_err(anyhow::Error::msg)?;
        }
        CeqAction::Band {
            n,
            kind,
            freq,
            gain,
            q,
        } => {
            eq.bands[band(n)?] = Band {
                enabled: true,
                kind: kind.into(),
                freq,
                gain,
                q,
            };
        }
        CeqAction::BandOff { n } => eq.bands[band(n)?].enabled = false,
        CeqAction::Preamp { db } => eq.preamp = db,
    }
    send(match channel {
        Some(channel) => Request::SetEq { channel, eq },
        None => Request::SetMicEq { eq },
    })
}

fn mic(action: MicAction) -> Result<()> {
    let state = get_state()?;
    let mut m = MicPatch::default();
    match action {
        MicAction::Show => {
            print_mic(&state);
            return Ok(());
        }
        MicAction::On => m.enabled = Some(true),
        MicAction::Off => m.enabled = Some(false),
        MicAction::Noise { state } => m.noise_suppression = Some(on(state)),
        MicAction::Keyboard { state } => m.keyboard_suppression = Some(on(state)),
        MicAction::Agc { state } => m.auto_gain = Some(on(state)),
        MicAction::HighPass { state } => m.high_pass = Some(on(state)),
        MicAction::Gain { db } => m.gain_db = Some(db),
    }
    send(Request::SetMic { mic: m })
}

fn stream(action: StreamAction) -> Result<()> {
    let state = get_state()?;
    let enabled = |on| StreamPatch {
        enabled: Some(on),
        ..Default::default()
    };
    let patch = match action {
        StreamAction::Show => {
            print_stream(&state);
            return Ok(());
        }
        StreamAction::On => enabled(true),
        StreamAction::Off => enabled(false),
        StreamAction::Volume { source, percent } => StreamPatch::level(
            source.channel(),
            LevelPatch {
                volume: Some(percent.min(150)),
                mute: None,
            },
        ),
        StreamAction::Mute { source, state } => StreamPatch::level(
            source.channel(),
            LevelPatch {
                volume: None,
                mute: Some(on(state)),
            },
        ),
    };
    send(Request::SetStream { stream: patch })
}

fn print_stream(st: &State) {
    let s = &st.stream;
    let running = match (s.enabled, st.stream_running, &st.stream_error) {
        (false, _, _) => "off".to_owned(),
        (true, true, _) => "on: record \"Sintonia Stream\" in OBS".to_owned(),
        (true, false, Some(e)) => format!("not running: {e}"),
        (true, false, None) => "starting".to_owned(),
    };
    println!("Stream:   {running}");
    let lv = |l: sintonia_ipc::StreamLevel| {
        if l.mute {
            "muted".to_owned()
        } else {
            format!("{}%", l.volume)
        }
    };
    println!(
        "  game {}, chat {}, media {}, aux {}, mic {}",
        lv(s.game),
        lv(s.chat),
        lv(s.media),
        lv(s.aux),
        lv(s.mic)
    );
}

fn print_mic(st: &State) {
    let m: &MicSettings = &st.mic;
    let yn = |b: bool| if b { "on" } else { "off" };
    let running = match (&st.mic_error, st.mic_running, m.enabled) {
        (_, _, false) => "off".to_owned(),
        (_, true, _) => "on (Sintonia Mic is the default input)".to_owned(),
        (Some(e), false, _) => format!("not running: {e}"),
        (None, false, _) => "starting".to_owned(),
    };
    println!("Mic:      {running}");
    println!(
        "  noise reduction {}, keyboard clicks {}, auto gain {}, high-pass {}",
        yn(m.noise_suppression),
        yn(m.keyboard_suppression),
        yn(m.auto_gain),
        yn(m.high_pass)
    );
    println!(
        "  gain {:+.1} dB, EQ {}",
        m.gain_db,
        yn(st.mic_eq.enabled && !st.mic_eq.is_flat())
    );
}

fn send(req: Request) -> Result<()> {
    match call(&req)? {
        Response::Error { message } => bail!(message),
        _ => Ok(()),
    }
}

fn print_eq(title: &str, eq: &ChannelEq) {
    println!(
        "{} EQ: {}  preamp {:+.1} dB",
        title,
        if eq.enabled { "on" } else { "off" },
        eq.preamp
    );
    for (i, b) in eq.bands.iter().enumerate() {
        if b.enabled {
            let gain = if b.kind.uses_gain() {
                format!("{:+5.1} dB", b.gain)
            } else {
                "        ".into()
            };
            println!(
                "  {:>2}  {:<10} {:>7.0} Hz  {gain}  Q {:.2}",
                i + 1,
                b.kind.title(),
                b.freq,
                b.q
            );
        } else {
            println!("  {:>2}  (off)", i + 1);
        }
    }
}
