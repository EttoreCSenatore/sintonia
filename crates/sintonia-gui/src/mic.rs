//! Microphone page: "Sintonia Mic" (noise reduction, gain, EQ) with live
//! level meters for the raw headset mic and the processed one.

use std::cell::{Cell, RefCell};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::glib;
use sintonia_ipc::mic::{GAIN_RANGE, MIC_SOURCE};
use sintonia_ipc::{MicPatch, Request, State};

use crate::ctx::CtxRef;
use crate::i18n::{tr, trf};
use crate::pages::Updater;

const GRACE: Duration = Duration::from_millis(1500);
/// Meter scale: -80 dBFS .. 0 dBFS (low enough to show room noise).
const FLOOR_DB: f64 = -80.0;

type SetSwitch = fn(&mut MicPatch, bool);

/// A level meter fed by `pw-record` on a worker thread while it runs.
struct Meter {
    bar: gtk::LevelBar,
    label: gtk::Label,
    child: RefCell<Option<Child>>,
    shown: Rc<Cell<f64>>,
}

impl Meter {
    fn new() -> (Rc<Self>, gtk::Box) {
        let bar = gtk::LevelBar::for_interval(0.0, 1.0);
        bar.set_width_request(240);
        bar.set_valign(gtk::Align::Center);
        // Green, then yellow near -12 dBFS, red near clipping.
        bar.remove_offset_value(Some(gtk::LEVEL_BAR_OFFSET_LOW));
        bar.remove_offset_value(Some(gtk::LEVEL_BAR_OFFSET_HIGH));
        bar.remove_offset_value(Some(gtk::LEVEL_BAR_OFFSET_FULL));
        bar.add_offset_value(gtk::LEVEL_BAR_OFFSET_HIGH, db_to_bar(-12.0));
        bar.add_offset_value(gtk::LEVEL_BAR_OFFSET_LOW, db_to_bar(-3.0));
        bar.add_offset_value(gtk::LEVEL_BAR_OFFSET_FULL, 1.0);
        let label = gtk::Label::new(Some("—"));
        label.set_width_chars(8);
        label.set_xalign(1.0);
        label.add_css_class("numeric");
        label.add_css_class("dim-label");
        let b = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        b.append(&bar);
        b.append(&label);
        let me = Rc::new(Self {
            bar,
            label,
            child: RefCell::new(None),
            shown: Rc::new(Cell::new(FLOOR_DB)),
        });
        (me, b)
    }

    /// True while its pw-record is alive (a dead one is forgotten).
    fn running(&self) -> bool {
        let mut child = self.child.borrow_mut();
        if child
            .as_mut()
            .is_some_and(|c| !matches!(c.try_wait(), Ok(None)))
        {
            *child = None;
        }
        child.is_some()
    }

    /// Start metering `target` (a PipeWire node name).
    fn start(self: &Rc<Self>, target: &str) {
        self.stop();
        let child = Command::new("pw-record")
            .args([
                "--target",
                target,
                "--rate",
                "16000",
                "--channels",
                "1",
                "--format",
                "s16",
                "-P",
                "{ node.name = \"sintonia_meter\" application.name = \"Sintonia level meter\" node.dont-reconnect = true }",
                "--raw",
                "-",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = child else {
            self.label.set_text(tr("no pw-record"));
            return;
        };
        let mut out = child.stdout.take().expect("piped");
        *self.child.borrow_mut() = Some(child);
        let (tx, rx) = async_channel::bounded::<f64>(8);
        std::thread::spawn(move || {
            // 50 ms of 16 kHz s16 mono.
            let mut buf = [0u8; 1600];
            while out.read_exact(&mut buf).is_ok() {
                let peak = buf
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| i16::from_le_bytes(*c).unsigned_abs())
                    .max()
                    .unwrap_or(0);
                let db = 20.0 * (peak.max(1) as f64 / 32768.0).log10();
                if tx.send_blocking(db).is_err() {
                    break;
                }
            }
        });
        let me = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            while let Ok(db) = rx.recv().await {
                let Some(me) = me.upgrade() else { break };
                // Fast rise, slow fall, like a hardware meter.
                let v = db.max(me.shown.get() - 3.0).max(FLOOR_DB);
                me.shown.set(v);
                me.bar.set_value(db_to_bar(v));
                me.label.set_text(&if v <= FLOOR_DB {
                    tr("silence").into()
                } else {
                    format!("{v:.0} dB")
                });
            }
        });
    }

    fn stop(&self) {
        if let Some(mut c) = self.child.borrow_mut().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        self.shown.set(FLOOR_DB);
        self.bar.set_value(0.0);
        self.label.set_text("—");
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        self.stop();
    }
}

fn db_to_bar(db: f64) -> f64 {
    ((db - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0)
}

fn switch(title: &str, subtitle: &str) -> adw::SwitchRow {
    let r = adw::SwitchRow::new();
    r.set_title(title);
    r.set_subtitle(subtitle);
    r
}

pub fn page(ctx: &CtxRef) -> (adw::PreferencesPage, Updater) {
    let page = adw::PreferencesPage::new();

    let main = adw::PreferencesGroup::new();
    main.set_title("Sintonia Mic");
    main.set_description(Some(
        tr("Your headset mic with noise reduction, like Sonar’s ClearCast. It becomes the default input, so apps that use the default get it; in Discord, OBS and the like choose “Sintonia Mic” or Default."),
    ));
    let enabled = switch(tr("Use Sintonia Mic"), "");
    main.add(&enabled);
    page.add(&main);

    let levels = adw::PreferencesGroup::new();
    levels.set_title(tr("Level"));
    levels.set_description(Some(
        tr("Talk, then stay quiet, to hear (see) the difference. Meters run only while this page is open."),
    ));
    let (raw_meter, raw_box) = Meter::new();
    let (out_meter, out_box) = Meter::new();
    let raw_row = adw::ActionRow::new();
    raw_row.set_title(tr("Headset mic"));
    raw_row.set_subtitle(tr("Straight from the headset"));
    raw_row.add_suffix(&raw_box);
    let out_row = adw::ActionRow::new();
    out_row.set_title("Sintonia Mic");
    out_row.set_subtitle(tr("What others hear"));
    out_row.add_suffix(&out_box);
    levels.add(&raw_row);
    levels.add(&out_row);
    page.add(&levels);

    let proc = adw::PreferencesGroup::new();
    proc.set_title(tr("Voice processing"));
    proc.set_description(Some(
        tr("Runs on your computer (WebRTC, the engine browsers use for calls). Hardware mic volume and the mute light are on the Headset page."),
    ));
    let noise = switch(
        tr("Noise reduction"),
        tr("Fans, traffic, hum and other steady noise"),
    );
    let keyboard = switch(tr("Keyboard suppression"), tr("Key and mouse clicks"));
    let agc = switch(tr("Auto gain"), tr("Keeps your voice at a steady level"));
    let high_pass = switch(
        tr("Rumble filter"),
        tr("Cuts low frequencies: desk bumps, breath, wind"),
    );
    let gain = adw::SpinRow::with_range(GAIN_RANGE.0 as f64, GAIN_RANGE.1 as f64, 0.5);
    gain.set_title(tr("Gain"));
    gain.set_subtitle(tr("dB after processing"));
    gain.set_digits(1);
    let eq_row = adw::ActionRow::new();
    eq_row.set_title(tr("Mic equalizer"));
    let eq_button = gtk::Button::with_label(tr("Edit…"));
    eq_button.set_valign(gtk::Align::Center);
    eq_row.add_suffix(&eq_button);
    eq_row.set_activatable_widget(Some(&eq_button));
    for r in [&noise, &keyboard, &agc, &high_pass] {
        proc.add(r);
    }
    proc.add(&gain);
    proc.add(&eq_row);
    page.add(&proc);

    let touched: Rc<Cell<Option<Instant>>> = Rc::new(Cell::new(None));
    // Each control sends only its own value.
    let send = {
        let (ctx, touched) = (ctx.clone(), touched.clone());
        Rc::new(move |patch: MicPatch| {
            if ctx.updating.get() {
                return;
            }
            touched.set(Some(Instant::now()));
            ctx.send(Request::SetMic { mic: patch });
        })
    };
    let switches: [(&adw::SwitchRow, SetSwitch); 5] = [
        (&enabled, |p, on| p.enabled = Some(on)),
        (&noise, |p, on| p.noise_suppression = Some(on)),
        (&keyboard, |p, on| p.keyboard_suppression = Some(on)),
        (&agc, |p, on| p.auto_gain = Some(on)),
        (&high_pass, |p, on| p.high_pass = Some(on)),
    ];
    for (row, set) in switches {
        let send = send.clone();
        row.connect_active_notify(move |r| {
            let mut patch = MicPatch::default();
            set(&mut patch, r.is_active());
            send(patch);
        });
    }
    {
        let send = send.clone();
        gain.connect_value_notify(move |r| {
            send(MicPatch {
                gain_db: Some(r.value() as f32),
                ..Default::default()
            })
        });
    }
    {
        let ctx = ctx.clone();
        eq_button.connect_clicked(move |_| {
            if let Some(open) = ctx.open_mic_eq.borrow().clone() {
                open();
            }
        });
    }

    // Meters follow the page being on screen and the mic running.
    let mic_running = Rc::new(Cell::new(false));
    let raw_source: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let sync_meters = {
        let (page, raw_meter, out_meter, mic_running, raw_source) = (
            page.downgrade(),
            raw_meter.clone(),
            out_meter.clone(),
            mic_running.clone(),
            raw_source.clone(),
        );
        Rc::new(move || {
            let on_screen = page.upgrade().is_some_and(|p| p.is_mapped());
            match (on_screen, raw_source.borrow().as_deref()) {
                (true, Some(src)) if !raw_meter.running() => raw_meter.start(src),
                (false, _) | (_, None) => raw_meter.stop(),
                _ => {}
            }
            if on_screen && mic_running.get() {
                if !out_meter.running() {
                    out_meter.start(MIC_SOURCE);
                }
            } else {
                out_meter.stop();
            }
        })
    };
    {
        let f = sync_meters.clone();
        page.connect_map(move |_| f());
        let f = sync_meters.clone();
        page.connect_unmap(move |_| f());
    }

    let update = move |st: &State| {
        // The raw mic's PipeWire name (cheap, but only needed on screen).
        if raw_row.is_mapped() && raw_source.borrow().is_none() {
            *raw_source.borrow_mut() = sintonia_audio::find_headset_source().ok().flatten();
        }
        let was_running = mic_running.replace(st.mic_running);
        if was_running != st.mic_running || raw_source.borrow().is_some() {
            sync_meters();
        }
        let m = &st.mic;
        enabled.set_subtitle(&match (&st.mic_error, st.mic_running, m.enabled) {
            (_, _, false) => tr("Off: apps use the plain headset mic").to_owned(),
            (_, true, _) => tr("On, and the default input").to_owned(),
            (Some(e), false, _) => trf("Not running: {error}", &[("error", &tr(e))]),
            (None, false, _) => tr("Starting…").to_owned(),
        });
        proc.set_sensitive(m.enabled);
        let eq = &st.mic_eq;
        eq_row.set_subtitle(&if !eq.enabled || eq.is_flat() {
            tr("Off").to_owned()
        } else {
            sintonia_ipc::eq::builtin_presets()
                .into_iter()
                .map(|(n, e)| (n.to_owned(), e))
                .chain(st.eq_presets.iter().cloned())
                .find(|(_, p)| p == eq)
                .map_or(tr("Custom").to_owned(), |(n, _)| n)
        });
        if touched.get().is_some_and(|t| t.elapsed() < GRACE) {
            return;
        }
        enabled.set_active(m.enabled);
        noise.set_active(m.noise_suppression);
        keyboard.set_active(m.keyboard_suppression);
        agc.set_active(m.auto_gain);
        high_pass.set_active(m.high_pass);
        gain.set_value(m.gain_db as f64);
    };
    (page, Box::new(update))
}
