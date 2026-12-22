//! sintoniad: keeps the headset configured, runs the Game/Chat/Media/Aux
//! virtual channels, follows the ChatMix wheel and routes apps.

mod config;

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use config::{Config, Route};
use sintonia_audio as audio;
use sintonia_device::{Headset, Report, Setting, Status};
use sintonia_ipc::look::{Language, Look};
use sintonia_ipc::{Channel, ChannelState, Request, Response, State};

#[derive(Default)]
struct Shared {
    config: Config,
    device: Option<String>,
    status: Option<Status>,
    audio_error: Option<String>,
    mic_error: Option<String>,
    stream_error: Option<String>,
}

type SharedRef = Arc<Mutex<Shared>>;

/// The running virtual channels, shared by the audio loop and IPC requests.
static MIXER: Mutex<Option<audio::Mixer>> = Mutex::new(None);
/// "Sintonia Mic", when running. Lock order: never lock `Shared` first and
/// then MIC; the other way round is fine.
static MIC: Mutex<Option<audio::MicChain>> = Mutex::new(None);
/// "Sintonia Stream", when streamer mode is on. Same lock order as MIC.
static STREAM: Mutex<Option<audio::StreamMix>> = Mutex::new(None);
/// Default input to restore when Sintonia Mic stops.
static PREVIOUS_SOURCE: Mutex<Option<String>> = Mutex::new(None);

enum DevMsg {
    Report(Report),
    ReaderGone,
    Apply(Setting),
}

fn log(msg: impl AsRef<str>) {
    eprintln!("sintoniad: {}", msg.as_ref());
}

fn main() -> Result<()> {
    // One daemon per user: a second one would create duplicate channels.
    if UnixStream::connect(sintonia_ipc::socket_path()).is_ok() {
        anyhow::bail!("another sintoniad is already running");
    }
    let config = Config::load()?;
    let shared: SharedRef = Arc::new(Mutex::new(Shared {
        config,
        ..Default::default()
    }));
    let running = Arc::new(AtomicBool::new(true));
    {
        let running = running.clone();
        ctrlc::set_handler(move || running.store(false, Ordering::SeqCst))?;
    }

    let (dev_tx, dev_rx) = mpsc::channel::<DevMsg>();
    {
        let (shared, tx) = (shared.clone(), dev_tx.clone());
        thread::spawn(move || device_loop(shared, tx, dev_rx));
    }
    {
        let (shared, tx) = (shared.clone(), dev_tx.clone());
        thread::spawn(move || {
            if let Err(e) = ipc_server(shared, tx) {
                // Without the socket nothing can control us: exit cleanly so
                // the channels are removed and systemd can restart us.
                log(format!("IPC server stopped: {e:#}"));
                let _ = std::process::Command::new("kill")
                    .args(["-TERM", &std::process::id().to_string()])
                    .status();
            }
        });
    }

    audio_loop(&shared, &running);
    log("stopped");
    Ok(())
}

// ---------------------------------------------------------------- device

fn device_loop(shared: SharedRef, tx: Sender<DevMsg>, rx: Receiver<DevMsg>) {
    let mut last_error = String::new();
    let wheel = wheel_thread();
    loop {
        let mut headset = match Headset::open_first() {
            Ok(h) => h,
            Err(e) => {
                let msg = e.to_string();
                if msg != last_error {
                    log(&msg);
                    last_error = msg;
                }
                {
                    let mut s = shared.lock().unwrap();
                    s.device = None;
                    s.status = None;
                }
                // Settings are already saved and restored on connect: drop
                // queued ones, and any late word from the old readers.
                while rx.try_recv().is_ok() {}
                thread::sleep(Duration::from_secs(2));
                continue;
            }
        };
        last_error.clear();
        log(format!(
            "found {} at {}",
            headset.info.model.name,
            headset.info.hidraw.display()
        ));
        shared.lock().unwrap().device = Some(headset.info.model.name.to_owned());

        let readers = headset
            .reader()
            .and_then(|r| Ok((r, headset.event_reader()?)));
        match readers {
            Ok((control, events)) => {
                spawn_reader(control, tx.clone());
                match events {
                    Some(events) => spawn_reader(events, tx.clone()),
                    None => log("no event interface: the wheel is read by polling only"),
                }
            }
            Err(e) => {
                log(format!("cannot read headset: {e}"));
                thread::sleep(Duration::from_secs(2));
                continue;
            }
        }

        run_device(&shared, &mut headset, &rx, &wheel);
        log("headset dongle disconnected");
        let mut s = shared.lock().unwrap();
        s.device = None;
        s.status = None;
    }
}

fn spawn_reader(mut reader: sintonia_device::HeadsetReader, tx: Sender<DevMsg>) {
    thread::spawn(move || {
        loop {
            match reader.next_report() {
                Ok(r) => {
                    if tx.send(DevMsg::Report(r)).is_err() {
                        return;
                    }
                }
                Err(_) => {
                    let _ = tx.send(DevMsg::ReaderGone);
                    return;
                }
            }
        }
    });
}

fn run_device(
    shared: &SharedRef,
    headset: &mut Headset,
    rx: &Receiver<DevMsg>,
    wheel: &Sender<(u8, u8)>,
) {
    let poll = Duration::from_millis(shared.lock().unwrap().config.poll_ms.max(50));
    let mut next_poll = Instant::now();
    let mut was_connected = false;
    let mut last_wheel: Option<(u8, u8)> = None;
    let mut battery = BatteryWatch::default();
    let mut turned = |now: (u8, u8)| {
        if last_wheel.replace(now) != Some(now) {
            let _ = wheel.send(now);
        }
    };
    loop {
        if Instant::now() >= next_poll {
            if headset.request_status().is_err() {
                return;
            }
            next_poll = Instant::now() + poll;
        }
        let msg = match rx.recv_timeout(next_poll.saturating_duration_since(Instant::now())) {
            Ok(m) => m,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        match msg {
            DevMsg::ReaderGone => return,
            DevMsg::Apply(setting) => {
                if let Err(e) = headset.apply(&setting) {
                    log(format!("cannot apply {setting:?}: {e}"));
                }
            }
            DevMsg::Report(Report::Status(status)) => {
                // Headset turned on (or first seen): restore its settings.
                if status.connected && !was_connected {
                    let settings = shared.lock().unwrap().config.settings.clone();
                    for s in &settings {
                        if let Err(e) = headset.apply(s) {
                            log(format!("cannot restore {s:?}: {e}"));
                        }
                    }
                    if !settings.is_empty() {
                        log(format!("restored {} headset settings", settings.len()));
                    }
                }
                was_connected = status.connected;
                turned((status.chatmix_game, status.chatmix_chat));
                let app = {
                    let mut g = shared.lock().unwrap();
                    g.status = Some(status);
                    g.config.app
                };
                if let Some(alert) = battery.next(status, &app) {
                    notify_battery(alert, status.battery);
                }
            }
            DevMsg::Report(Report::ChatMix { game, chat }) => {
                turned((game, chat));
                if let Some(s) = shared.lock().unwrap().status.as_mut() {
                    s.chatmix_game = game;
                    s.chatmix_chat = chat;
                }
            }
            DevMsg::Report(Report::Other(_)) => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BatteryAlert {
    Low,
    Charged,
}

/// Decides when the battery deserves a notification.
#[derive(Default)]
struct BatteryWatch {
    previous: Option<Status>,
    /// Status replies in a row with the headset on.
    on_for: u32,
}

impl BatteryWatch {
    /// Replies (about one a second) after turn-on before its battery level
    /// is trusted.
    const SETTLE: u32 = 3;

    fn next(&mut self, now: Status, app: &sintonia_ipc::AppSettings) -> Option<BatteryAlert> {
        let before = self.previous.replace(now);
        if !now.connected {
            self.on_for = 0;
            return None;
        }
        self.on_for = self.on_for.saturating_add(1);
        let low = app.low_battery_percent;
        let is_low = match self.on_for.cmp(&Self::SETTLE) {
            std::cmp::Ordering::Less => return None,
            // Turned on with little battery left.
            std::cmp::Ordering::Equal => now.battery <= low,
            std::cmp::Ordering::Greater => {
                before.is_some_and(|b| [low, 5].iter().any(|l| b.battery > *l && now.battery <= *l))
            }
        };
        if is_low && !now.charging && app.notify_low_battery {
            return Some(BatteryAlert::Low);
        }
        let filled = now.charging && now.battery == 100;
        (self.on_for > Self::SETTLE
            && filled
            && before.is_some_and(|b| b.battery < 100)
            && app.notify_charged)
            .then_some(BatteryAlert::Charged)
    }
}

fn notify_battery(alert: BatteryAlert, battery: u8) {
    let pt = Look::load().language.resolve() == Language::PtBr;
    let (text, urgency) = match alert {
        BatteryAlert::Low if pt => (format!("Bateria do headset em {battery}%"), "critical"),
        BatteryAlert::Low => (format!("Headset battery at {battery}%"), "critical"),
        BatteryAlert::Charged if pt => ("Headset com carga completa".to_owned(), "normal"),
        BatteryAlert::Charged => ("Headset fully charged".to_owned(), "normal"),
    };
    let child = std::process::Command::new("notify-send")
        .args(["-a", "Sintonia", "-i", "audio-headset", "-u", urgency])
        .args(["Sintonia", &text])
        .spawn();
    if let Ok(mut child) = child {
        thread::spawn(move || child.wait()); // or it stays as a zombie
    }
}

/// Applies the ChatMix wheel. Each change runs a few commands, so on its own
/// thread, and positions passed in the meantime are skipped.
fn wheel_thread() -> Sender<(u8, u8)> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        while let Some((game, chat)) = latest(&rx) {
            if let Err(e) = audio::set_wheel(&audio::wheel_levels(game, chat)) {
                log(format!("cannot apply ChatMix: {e:#}"));
            }
        }
    });
    tx
}

/// Wait for a value, then take the newest one queued. None: no more senders.
fn latest<T>(rx: &Receiver<T>) -> Option<T> {
    let first = rx.recv().ok()?;
    Some(rx.try_iter().last().unwrap_or(first))
}

// ----------------------------------------------------------------- audio

fn audio_loop(shared: &SharedRef, running: &AtomicBool) {
    let mut previous_default: Option<String> = None;
    let mut watching = false;
    let links_changed = watch_links();

    while running.load(Ordering::SeqCst) {
        let headset_sink = audio::find_headset_sink().ok().flatten();
        let mut mixer = MIXER.lock().unwrap();
        let needs_restart = match (&mut *mixer, &headset_sink) {
            (Some(m), Some(sink)) => !m.healthy() || &m.headset_sink != sink,
            (Some(_), None) => true,
            (None, _) => true,
        };
        if needs_restart {
            let ours = output_is_ours();
            if mixer.take().is_some() {
                log("virtual channels stopped (headset audio went away)");
                restore_default(&mut previous_default, ours);
            }
            match headset_sink {
                Some(sink) => match start_audio(shared, &sink, &mut previous_default) {
                    Ok(m) => {
                        *mixer = Some(m);
                        shared.lock().unwrap().audio_error = None;
                        if !watching {
                            watching = true;
                            let shared = shared.clone();
                            audio::watch_new_streams(move |idx| route_stream(&shared, idx));
                        }
                    }
                    Err(e) => set_audio_error(shared, format!("{e:#}")),
                },
                None => {
                    set_audio_error(shared, "headset audio output not found in PipeWire".into())
                }
            }
        }
        drop(mixer);
        mic_tick(shared);
        stream_tick(shared);
        demand_tick(shared);
        // Wait ~2 s, but react at once when an app starts or stops
        // recording Sintonia Mic or Sintonia Stream.
        let until = Instant::now() + Duration::from_secs(2);
        while running.load(Ordering::SeqCst) && Instant::now() < until {
            if links_changed
                .recv_timeout(Duration::from_millis(100))
                .is_ok()
            {
                thread::sleep(Duration::from_millis(30));
                while links_changed.try_recv().is_ok() {}
                demand_tick(shared);
            }
        }
    }
    let ours = output_is_ours();
    MIXER.lock().unwrap().take();
    restore_default(&mut previous_default, ours);
    stop_mic(&mut MIC.lock().unwrap());
    STREAM.lock().unwrap().take();
}

/// Start, check (and relink) or stop "Sintonia Stream" to match settings.
/// It needs the channels: without them it waits.
fn stream_tick(shared: &SharedRef) {
    let settings = shared.lock().unwrap().config.stream;
    let channels_up = MIXER.lock().unwrap().is_some();
    let mut stream = STREAM.lock().unwrap();
    if !settings.enabled || !channels_up {
        if stream.take().is_some() {
            log("Sintonia Stream stopped");
        }
        shared.lock().unwrap().stream_error = None;
        return;
    }
    if let Some(s) = stream.as_mut()
        && s.healthy()
    {
        return;
    }
    stream.take();
    let error = match audio::StreamMix::start(&settings) {
        Ok(s) => {
            *stream = Some(s);
            log("Sintonia Stream up");
            None
        }
        Err(e) => Some(format!("{e:#}")),
    };
    let mut g = shared.lock().unwrap();
    if let Some(msg) = &error
        && g.stream_error.as_ref() != Some(msg)
    {
        log(msg);
    }
    g.stream_error = error;
}

/// Link the mic processing and the stream mix only while something records
/// them. Unlinked they stay idle, and so do the headset mic and idle
/// channels: no CPU spent on audio nobody hears.
fn demand_tick(shared: &SharedRef) {
    let Ok(rec) = audio::recorded() else { return };
    let mic_in_stream = {
        let g = shared.lock().unwrap();
        g.config.stream.enabled && !g.config.stream.mic.mute
    };
    if let Some(m) = STREAM.lock().unwrap().as_mut()
        && let Err(e) = m.demand(rec.stream)
    {
        log(format!("Sintonia Stream: {e:#}"));
    }
    if let Some(m) = MIC.lock().unwrap().as_mut()
        && let Err(e) = m.demand(rec.mic || (rec.stream && mic_in_stream))
    {
        log(format!("Sintonia Mic: {e:#}"));
    }
}

/// `pw-link -m` prints a line whenever a link appears or goes away; each
/// one is a nudge to re-check what is being recorded.
fn watch_links() -> Receiver<()> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        loop {
            let child = std::process::Command::new("pw-link")
                .args(["-m", "-l", "-o"])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::null())
                .spawn();
            if let Ok(mut child) = child {
                if let Some(out) = child.stdout.take() {
                    for line in BufReader::new(out).lines() {
                        let Ok(line) = line else { break };
                        if line.contains("|->")
                            && (line.starts_with('+') || line.starts_with('-'))
                            && tx.send(()).is_err()
                        {
                            return;
                        }
                    }
                }
                let _ = child.kill();
                let _ = child.wait();
            }
            // PipeWire restarted or pw-link is missing: try again later.
            thread::sleep(Duration::from_secs(2));
        }
    });
    rx
}

/// Start, check or stop "Sintonia Mic" to match the settings.
fn mic_tick(shared: &SharedRef) {
    let (settings, eq, make_default) = {
        let g = shared.lock().unwrap();
        (
            g.config.mic,
            g.config.mic_eq.clone(),
            g.config.app.make_default_input,
        )
    };
    let mut mic = MIC.lock().unwrap();
    if !settings.enabled {
        if stop_mic(&mut mic) {
            log("Sintonia Mic stopped");
        }
        shared.lock().unwrap().mic_error = None;
        return;
    }
    let source = audio::find_headset_source().ok().flatten();
    if let (Some(m), Some(src)) = (&mut *mic, &source)
        && &m.source == src
        && m.healthy()
    {
        return;
    }
    let ours = input_is_ours();
    if mic.take().is_some() {
        log("Sintonia Mic stopped (restarting)");
    }
    let result = match &source {
        None => Err(anyhow::anyhow!("headset microphone not found in PipeWire")),
        Some(src) => audio::MicChain::start(src, &settings, &eq),
    };
    let error = match result {
        Ok(m) => {
            *mic = Some(m);
            log(format!("Sintonia Mic up on {}", source.unwrap_or_default()));
            if make_default {
                let current = audio::default_source().unwrap_or_default();
                let mut prev = PREVIOUS_SOURCE.lock().unwrap();
                if !current.starts_with("sintonia_") && prev.is_none() {
                    *prev = Some(current);
                }
                if let Err(e) = audio::set_default_source(sintonia_ipc::mic::MIC_SOURCE) {
                    log(format!("cannot make Sintonia Mic the default input: {e:#}"));
                }
            }
            None
        }
        Err(e) => {
            if ours {
                restore_default_source();
            }
            Some(format!("{e:#}"))
        }
    };
    let mut g = shared.lock().unwrap();
    if let Some(msg) = &error
        && g.mic_error.as_ref() != Some(msg)
    {
        log(msg);
    }
    g.mic_error = error;
}

/// Is Sintonia Mic the default input? Asked before stopping it: a mic the
/// user picked instead (say, a USB one) must stay the default.
fn input_is_ours() -> bool {
    audio::default_source().is_ok_and(|s| s == sintonia_ipc::mic::MIC_SOURCE)
}

/// Stop Sintonia Mic; true if it was running.
fn stop_mic(mic: &mut Option<audio::MicChain>) -> bool {
    if mic.is_none() {
        return false;
    }
    let ours = input_is_ours();
    mic.take();
    if ours {
        restore_default_source();
    } else {
        // The user chose another input: that one is remembered next time.
        PREVIOUS_SOURCE.lock().unwrap().take();
    }
    true
}

/// Give the default input back: the one from before Sintonia Mic, or the
/// headset's own mic when that is unknown (e.g. after a restart).
fn restore_default_source() {
    let previous = PREVIOUS_SOURCE.lock().unwrap().take();
    let name = previous.or_else(|| audio::find_headset_source().ok().flatten());
    if let Some(name) = name
        && audio::set_default_source(&name).is_ok()
    {
        log(format!("default input restored to {name}"));
    }
}

fn set_audio_error(shared: &SharedRef, msg: String) {
    let mut g = shared.lock().unwrap();
    if g.audio_error.as_deref() != Some(&msg) {
        log(&msg);
    }
    g.audio_error = Some(msg);
}

fn start_audio(
    shared: &SharedRef,
    sink: &str,
    previous_default: &mut Option<String>,
) -> Result<audio::Mixer> {
    let (eqs, surround) = {
        let g = shared.lock().unwrap();
        (g.config.eq.clone().into_iter().collect(), g.config.surround)
    };
    let mixer = audio::Mixer::start(sink, &eqs, surround)?;
    log(format!("virtual channels up on {sink}"));
    let (make_default, wheel) = {
        let g = shared.lock().unwrap();
        (
            g.config.app.make_default_output,
            g.status.map(|s| (s.chatmix_game, s.chatmix_chat)),
        )
    };
    if make_default {
        let current = audio::default_sink().unwrap_or_default();
        if !current.starts_with("sintonia_") && previous_default.is_none() {
            *previous_default = Some(current);
        }
        audio::set_default_sink(&audio::sink_name(Channel::Game))?;
    }
    if let Some((g, c)) = wheel {
        audio::set_wheel(&audio::wheel_levels(g, c))?;
    }
    // Route streams that were already playing.
    for s in audio::streams()? {
        route_stream(shared, s.index);
    }
    Ok(mixer)
}

/// Is one of our channels the default output? Asked before stopping them:
/// if the user picked something else meanwhile, that choice stays.
fn output_is_ours() -> bool {
    audio::default_sink().is_ok_and(|s| s.starts_with("sintonia_"))
}

fn restore_default(previous: &mut Option<String>, ours: bool) {
    if let Some(name) = previous.take()
        && ours
        && audio::set_default_sink(&name).is_ok()
    {
        log(format!("default output restored to {name}"));
    }
}

/// Send a new app to the channel its rule says, if any.
fn route_stream(shared: &SharedRef, index: u32) {
    let Ok(Some(text)) = audio::stream_match_text(index) else {
        return;
    };
    let Some(ch) = shared.lock().unwrap().config.route_for(&text) else {
        return;
    };
    // A move made while the session manager is still connecting a new stream
    // is accepted but then undone (about 1 in 3), or fails with "no such
    // entity". So look again a moment later, off the caller's thread.
    thread::spawn(move || {
        let mut result = Ok(());
        for wait in [150, 150, 300, 600] {
            result = audio::move_stream(index, ch);
            thread::sleep(Duration::from_millis(wait));
            let Ok(streams) = audio::streams() else {
                continue;
            };
            match streams.iter().find(|s| s.index == index) {
                None => return, // the app stopped playing
                Some(s) if s.channel == Some(ch) => return,
                Some(_) => {}
            }
        }
        let why = result.map_or_else(|e| format!("{e:#}"), |()| "it was moved back".into());
        log(format!(
            "cannot route stream {index} to {}: {why}",
            ch.as_str()
        ));
    });
}

// ------------------------------------------------------------------- IPC

fn ipc_server(shared: SharedRef, dev: Sender<DevMsg>) -> Result<()> {
    let path = sintonia_ipc::socket_path();
    if UnixStream::connect(&path).is_ok() {
        anyhow::bail!("another sintoniad is already running");
    }
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path)?;
    // Socket lives in the user's private runtime dir; tighten anyway.
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    for conn in listener.incoming().flatten() {
        let (shared, dev) = (shared.clone(), dev.clone());
        thread::spawn(move || {
            let _ = serve(conn, &shared, &dev);
        });
    }
    Ok(())
}

fn serve(conn: UnixStream, shared: &SharedRef, dev: &Sender<DevMsg>) -> Result<()> {
    let mut writer = conn.try_clone()?;
    for line in BufReader::new(conn).lines() {
        let line = line?;
        let response = match serde_json::from_str::<Request>(&line) {
            Ok(req) => handle(req, shared, dev).unwrap_or_else(|e| Response::Error {
                message: format!("{e:#}"),
            }),
            Err(e) => Response::Error {
                message: format!("bad request: {e}"),
            },
        };
        let mut out = serde_json::to_string(&response)?;
        out.push('\n');
        writer.write_all(out.as_bytes())?;
    }
    Ok(())
}

fn handle(req: Request, shared: &SharedRef, dev: &Sender<DevMsg>) -> Result<Response> {
    Ok(match req {
        Request::GetState => Response::State(state(shared)),
        Request::Set { setting } => {
            sintonia_device::encode(&setting)?; // validate before queueing
            // Saved before replying, so the next GetState already shows it;
            // queued under the same lock, so both keep the same order.
            let mut g = shared.lock().unwrap();
            g.config.remember(setting);
            g.config.save()?;
            dev.send(DevMsg::Apply(setting))?;
            Response::Ok
        }
        Request::SetVolume { channel, volume } => {
            audio::set_channel_volume(channel, volume.min(150))?;
            Response::Ok
        }
        Request::SetMute { channel, mute } => {
            audio::set_channel_mute(channel, mute)?;
            Response::Ok
        }
        Request::AddRoute { pattern, channel } => {
            let mut g = shared.lock().unwrap();
            g.config.routes.retain(|r| r.pattern != pattern);
            g.config.routes.insert(0, Route { pattern, channel });
            g.config.save()?;
            Response::Ok
        }
        Request::RemoveRoute { pattern } => {
            let mut g = shared.lock().unwrap();
            g.config.routes.retain(|r| r.pattern != pattern);
            g.config.save()?;
            Response::Ok
        }
        Request::SetEq { channel, eq } => {
            let eq = eq.normalized();
            // Held throughout: the last EQ saved is also the last applied.
            let mut mixer = MIXER.lock().unwrap();
            {
                let mut g = shared.lock().unwrap();
                g.config.eq.insert(channel, eq.clone());
                g.config.save()?;
            }
            if let Some(m) = mixer.as_mut() {
                m.set_eq(channel, &eq)?; // otherwise saved; applied when channels start
            }
            Response::Ok
        }
        Request::SaveEqPreset { name, eq } => {
            let name = name.trim().to_owned();
            if name.is_empty() {
                anyhow::bail!("preset name is empty");
            }
            let mut g = shared.lock().unwrap();
            g.config.eq_presets.retain(|p| p.name != name);
            g.config.eq_presets.push(config::NamedEq {
                name,
                eq: eq.normalized(),
            });
            g.config.save()?;
            Response::Ok
        }
        Request::DeleteEqPreset { name } => {
            let mut g = shared.lock().unwrap();
            g.config.eq_presets.retain(|p| p.name != name);
            g.config.save()?;
            Response::Ok
        }
        Request::SetMic { mic } => {
            {
                let mut g = shared.lock().unwrap();
                mic.apply(&mut g.config.mic);
                g.config.mic = g.config.mic.clamped();
                g.config.save()?;
            }
            apply_mic(shared)?;
            Response::Ok
        }
        Request::SetMicEq { eq } => {
            {
                let mut g = shared.lock().unwrap();
                g.config.mic_eq = eq.normalized();
                g.config.save()?;
            }
            apply_mic(shared)?;
            Response::Ok
        }
        Request::SetSurround { on } => {
            if on && audio::sofa_file().is_none() {
                anyhow::bail!("virtual surround needs HRTF data: install libmysofa");
            }
            let (game_eq, make_default, wheel) = {
                let mut g = shared.lock().unwrap();
                g.config.surround = on;
                g.config.save()?;
                (
                    g.config.eq.get(&Channel::Game).cloned().unwrap_or_default(),
                    g.config.app.make_default_output,
                    g.status.map(|s| (s.chatmix_game, s.chatmix_chat)),
                )
            };
            let result = match MIXER.lock().unwrap().as_mut() {
                Some(m) => m.set_surround(on, &game_eq),
                None => Ok(false), // saved; used when the channels start
            };
            if result.is_err() {
                // The channels are about to restart: not into what just failed.
                let mut g = shared.lock().unwrap();
                g.config.surround = !on;
                g.config.save()?;
            }
            let rebuilt = result?;
            if rebuilt {
                log(format!("Game surround {}", if on { "on" } else { "off" }));
                // Game's sink and output came back new: restore what lived on them.
                if make_default {
                    audio::set_default_sink(&audio::sink_name(Channel::Game))?;
                }
                if let Some((g, c)) = wheel {
                    audio::set_wheel(&audio::wheel_levels(g, c))?;
                }
            }
            Response::Ok
        }
        Request::SetStream { stream } => {
            {
                let mut g = shared.lock().unwrap();
                let was = g.config.stream.enabled;
                stream.apply(&mut g.config.stream);
                g.config.save()?;
                if g.config.stream.enabled != was {
                    log(format!(
                        "streamer mode turned {}",
                        if was { "off" } else { "on" }
                    ));
                }
            }
            let running = {
                let mut guard = STREAM.lock().unwrap();
                let now = shared.lock().unwrap().config.stream;
                match guard.as_mut() {
                    Some(s) if now.enabled => {
                        s.update(&now)?;
                        true
                    }
                    _ => false,
                }
            };
            if !running {
                stream_tick(shared); // start or stop it
            }
            Response::Ok
        }
        Request::SetApp { app } => {
            let (before, app) = {
                let mut g = shared.lock().unwrap();
                let before = g.config.app;
                app.apply(&mut g.config.app);
                g.config.app = g.config.app.clamped();
                g.config.save()?;
                (before, g.config.app)
            };
            // Default devices follow the switches right away.
            if app.make_default_output != before.make_default_output
                && MIXER.lock().unwrap().is_some()
            {
                if app.make_default_output {
                    audio::set_default_sink(&audio::sink_name(Channel::Game))?;
                } else if output_is_ours()
                    && let Some(sink) = audio::find_headset_sink()?
                {
                    audio::set_default_sink(&sink)?;
                }
            }
            if app.make_default_input != before.make_default_input && MIC.lock().unwrap().is_some()
            {
                if app.make_default_input {
                    audio::set_default_source(sintonia_ipc::mic::MIC_SOURCE)?;
                } else if input_is_ours() {
                    restore_default_source();
                }
            }
            Response::Ok
        }
        Request::MoveStream { index, channel } => {
            audio::move_stream(index, channel)?;
            Response::Ok
        }
    })
}

/// Apply saved mic settings now (starting or stopping it if needed).
fn apply_mic(shared: &SharedRef) -> Result<()> {
    let running = {
        let mut guard = MIC.lock().unwrap();
        // Read once MIC is ours: with several requests, the last one saved
        // is also the last one applied.
        let (mic, eq) = {
            let g = shared.lock().unwrap();
            (g.config.mic, g.config.mic_eq.clone())
        };
        match guard.as_mut() {
            Some(m) if mic.enabled => {
                m.update(&mic, &eq)?;
                true
            }
            _ => false,
        }
    };
    if !running {
        mic_tick(shared); // start or stop it
    }
    Ok(())
}

fn state(shared: &SharedRef) -> State {
    let g = shared.lock().unwrap();
    let wheel = g
        .status
        .map(|s| (s.chatmix_game, s.chatmix_chat))
        .unwrap_or((100, 100));
    let mut state = State {
        device: g.device.clone(),
        status: g.status,
        settings: g.config.settings.clone(),
        routes: g
            .config
            .routes
            .iter()
            .map(|r| (r.pattern.clone(), r.channel))
            .collect(),
        audio_error: g.audio_error.clone(),
        mic: g.config.mic,
        mic_eq: g.config.mic_eq.clone(),
        mic_error: g.mic_error.clone(),
        surround: g.config.surround,
        surround_available: audio::sofa_file().is_some(),
        stream: g.config.stream,
        app: g.config.app,
        version: env!("CARGO_PKG_VERSION").to_owned(),
        stream_error: g.stream_error.clone(),
        eq: Channel::ALL
            .iter()
            .map(|c| (*c, g.config.eq.get(c).cloned().unwrap_or_default()))
            .collect(),
        eq_presets: g
            .config
            .eq_presets
            .iter()
            .map(|p| (p.name.clone(), p.eq.clone()))
            .collect(),
        ..Default::default()
    };
    drop(g);
    state.mic_running = MIC.lock().unwrap().is_some();
    state.stream_running = STREAM.lock().unwrap().is_some();
    if state.audio_error.is_none() {
        for ch in Channel::ALL {
            if let Ok((volume, mute)) = audio::channel_volume(ch) {
                let wheel = match ch {
                    Channel::Game => wheel.0,
                    Channel::Chat => wheel.1,
                    _ => 100,
                };
                state.channels.push((
                    ch,
                    ChannelState {
                        volume,
                        mute,
                        wheel,
                    },
                ));
            }
        }
        state.streams = audio::streams().unwrap_or_default();
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(battery: u8, connected: bool, charging: bool) -> Status {
        Status {
            connected,
            charging,
            battery,
            chatmix_game: 100,
            chatmix_chat: 100,
        }
    }

    /// Alerts for a sequence of statuses, with the default settings (15 %).
    fn alerts(seq: &[Status]) -> Vec<BatteryAlert> {
        let mut w = BatteryWatch::default();
        let app = Default::default();
        seq.iter().filter_map(|s| w.next(*s, &app)).collect()
    }

    #[test]
    fn warns_when_turned_on_with_little_battery() {
        let on = status(10, true, false);
        assert_eq!(alerts(&[on; 10]), [BatteryAlert::Low]);
        // Again the next time it is turned on, not while it stays on.
        let off = status(0, false, false);
        assert_eq!(alerts(&[on, on, on, on, off, on, on, on, on]).len(), 2);
        // Enough battery, charging, or a wrong first reading: nothing.
        assert!(alerts(&[status(80, true, false); 5]).is_empty());
        assert!(alerts(&[status(10, true, true); 5]).is_empty());
        let good = status(80, true, false);
        assert!(alerts(&[status(0, true, false), good, good, good, good]).is_empty());
    }

    #[test]
    fn warns_when_a_level_is_crossed_and_when_charged() {
        let run = |levels: &[u8], charging| {
            let seq: Vec<_> = levels.iter().map(|b| status(*b, true, charging)).collect();
            alerts(&seq)
        };
        assert_eq!(run(&[20, 20, 20, 16, 15, 14, 6, 5, 4], false).len(), 2);
        assert_eq!(
            run(&[98, 98, 98, 99, 100, 100], true),
            [BatteryAlert::Charged]
        );
        let mut w = BatteryWatch::default();
        let quiet = sintonia_ipc::AppSettings {
            notify_low_battery: false,
            ..Default::default()
        };
        assert!((0..5).all(|_| w.next(status(3, true, false), &quiet).is_none()));
    }

    #[test]
    fn a_fast_wheel_skips_to_the_newest_position() {
        let (tx, rx) = mpsc::channel();
        for v in 0..50 {
            tx.send(v).unwrap();
        }
        assert_eq!(latest(&rx), Some(49));
        drop(tx);
        assert_eq!(latest(&rx), None);
    }
}
