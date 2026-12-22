//! Streamer mode group on the Mixer page: the "Sintonia Stream" mix for
//! OBS, with its own volume and mute per channel and for the mic.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use sintonia_ipc::{Channel, LevelPatch, Request, State, StreamLevel, StreamPatch};

use crate::ctx::CtxRef;
use crate::i18n::{tr, trf};
use crate::pages::Updater;

const GRACE: Duration = Duration::from_millis(1500);

struct LevelRow {
    row: adw::ActionRow,
    scale: gtk::Scale,
    mute: gtk::ToggleButton,
}

impl LevelRow {
    fn new(title: &str) -> Self {
        let row = adw::ActionRow::new();
        row.set_title(title);
        let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 150.0, 1.0);
        scale.set_hexpand(false);
        scale.set_width_request(340);
        scale.set_draw_value(true);
        scale.set_value_pos(gtk::PositionType::Left);
        scale.set_digits(0);
        scale.add_mark(100.0, gtk::PositionType::Bottom, None);
        let mute = gtk::ToggleButton::new();
        mute.set_valign(gtk::Align::Center);
        mute.set_tooltip_text(Some(tr("Mute on stream")));
        mute.add_css_class("flat");
        row.add_suffix(&scale);
        row.add_suffix(&mute);
        let me = Self { row, scale, mute };
        me.show(StreamLevel::default());
        me
    }

    fn show(&self, l: StreamLevel) {
        self.scale.set_value(l.volume as f64);
        self.mute.set_active(l.mute);
        style_mute(&self.mute, &self.scale);
    }
}

fn style_mute(mute: &gtk::ToggleButton, scale: &gtk::Scale) {
    let muted = mute.is_active();
    mute.set_icon_name(if muted {
        "audio-volume-muted-symbolic"
    } else {
        "audio-volume-high-symbolic"
    });
    scale.set_sensitive(!muted);
}

pub fn group(ctx: &CtxRef) -> (adw::PreferencesGroup, Updater) {
    let group = adw::PreferencesGroup::new();
    group.set_title(tr("Streamer mode"));
    group.set_description(Some(
        tr("A second mix for OBS: in OBS, add an Audio Input Capture of “Sintonia Stream”. Its volumes are separate from yours, and your EQ, surround and the ChatMix wheel don’t reach the stream."),
    ));
    let enabled = adw::SwitchRow::new();
    enabled.set_title("Sintonia Stream");
    group.add(&enabled);
    let channels: Vec<(Channel, LevelRow)> = Channel::ALL
        .into_iter()
        .map(|ch| (ch, LevelRow::new(ch.title())))
        .collect();
    let mic = LevelRow::new(tr("Mic"));
    mic.row.set_subtitle("Sintonia Mic");
    for (_, r) in &channels {
        group.add(&r.row);
    }
    group.add(&mic.row);

    let rows = Rc::new((enabled, channels, mic));
    let touched: Rc<Cell<Option<Instant>>> = Rc::new(Cell::new(None));
    // Each control sends only its own value.
    let send = {
        let (ctx, touched) = (ctx.clone(), touched.clone());
        Rc::new(move |patch: StreamPatch| {
            if ctx.updating.get() {
                return;
            }
            touched.set(Some(Instant::now()));
            ctx.send(Request::SetStream { stream: patch });
        })
    };
    {
        let (enabled, channels, mic) = &*rows;
        let f = send.clone();
        enabled.connect_active_notify(move |r| {
            f(StreamPatch {
                enabled: Some(r.is_active()),
                ..Default::default()
            })
        });
        let levels = channels.iter().map(|(ch, r)| (Some(*ch), r));
        for (ch, r) in levels.chain([(None, mic)]) {
            let f = send.clone();
            r.scale.connect_value_changed(move |s| {
                f(StreamPatch::level(
                    ch,
                    LevelPatch {
                        volume: Some(s.value().round() as u8),
                        mute: None,
                    },
                ))
            });
            let (f, scale) = (send.clone(), r.scale.clone());
            r.mute.connect_toggled(move |b| {
                style_mute(b, &scale);
                f(StreamPatch::level(
                    ch,
                    LevelPatch {
                        volume: None,
                        mute: Some(b.is_active()),
                    },
                ))
            });
        }
    }

    let update = move |st: &State| {
        let (enabled, channels, mic) = &*rows;
        let s = &st.stream;
        enabled.set_subtitle(&match (s.enabled, st.stream_running, &st.stream_error) {
            (false, _, _) => tr("Off").to_owned(),
            (true, true, _) => tr("On: record “Sintonia Stream” in OBS").to_owned(),
            (true, false, Some(e)) => trf("Not running: {error}", &[("error", &tr(e))]),
            (true, false, None) => tr("Starting…").to_owned(),
        });
        for (_, r) in channels {
            r.row.set_sensitive(s.enabled);
        }
        mic.row.set_sensitive(s.enabled);
        if touched.get().is_some_and(|t| t.elapsed() < GRACE) {
            return;
        }
        enabled.set_active(s.enabled);
        for (ch, r) in channels {
            r.show(s.level(*ch));
        }
        mic.show(s.mic);
    };
    (group, Box::new(update))
}
