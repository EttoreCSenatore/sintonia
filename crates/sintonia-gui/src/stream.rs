//! Streamer mode group on the Mixer page: the "Sintonia Stream" mix for
//! OBS, with its own volume and mute per channel and for the mic.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use sintonia_ipc::{Channel, Request, State, StreamLevel, StreamSettings};

use crate::ctx::CtxRef;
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
        mute.set_tooltip_text(Some("Mute on stream"));
        mute.add_css_class("flat");
        row.add_suffix(&scale);
        row.add_suffix(&mute);
        let me = Self { row, scale, mute };
        me.show(StreamLevel::default());
        me
    }

    fn read(&self) -> StreamLevel {
        StreamLevel {
            volume: self.scale.value().round() as u8,
            mute: self.mute.is_active(),
        }
    }

    fn show(&self, l: StreamLevel) {
        self.scale.set_value(l.volume as f64);
        self.mute.set_active(l.mute);
        self.style();
    }

    fn style(&self) {
        let muted = self.mute.is_active();
        self.mute.set_icon_name(if muted {
            "audio-volume-muted-symbolic"
        } else {
            "audio-volume-high-symbolic"
        });
        self.scale.set_sensitive(!muted);
    }
}

pub fn group(ctx: &CtxRef) -> (adw::PreferencesGroup, Updater) {
    let group = adw::PreferencesGroup::new();
    group.set_title("Streamer mode");
    group.set_description(Some(
        "A second mix for OBS: in OBS, add an Audio Input Capture of “Sintonia Stream”. Its volumes are separate from yours, and your EQ, surround and the ChatMix wheel don’t reach the stream.",
    ));
    let enabled = adw::SwitchRow::new();
    enabled.set_title("Sintonia Stream");
    group.add(&enabled);
    let channels: Vec<(Channel, LevelRow)> = Channel::ALL
        .into_iter()
        .map(|ch| (ch, LevelRow::new(ch.title())))
        .collect();
    let mic = LevelRow::new("Mic");
    mic.row.set_subtitle("Sintonia Mic");
    for (_, r) in &channels {
        group.add(&r.row);
    }
    group.add(&mic.row);

    let rows = Rc::new((enabled, channels, mic));
    let touched: Rc<Cell<Option<Instant>>> = Rc::new(Cell::new(None));
    let send = {
        let (ctx, rows, touched) = (ctx.clone(), rows.clone(), touched.clone());
        Rc::new(move || {
            let (enabled, channels, mic) = &*rows;
            for (_, r) in channels {
                r.style();
            }
            mic.style();
            if ctx.updating.get() {
                return;
            }
            touched.set(Some(Instant::now()));
            let mut s = StreamSettings {
                enabled: enabled.is_active(),
                mic: mic.read(),
                ..Default::default()
            };
            for (ch, r) in channels {
                *s.level_mut(*ch) = r.read();
            }
            ctx.send(Request::SetStream { stream: s });
        })
    };
    {
        let (enabled, channels, mic) = &*rows;
        let f = send.clone();
        enabled.connect_active_notify(move |_| f());
        for r in channels.iter().map(|(_, r)| r).chain([mic]) {
            let f = send.clone();
            r.scale.connect_value_changed(move |_| f());
            let f = send.clone();
            r.mute.connect_toggled(move |_| f());
        }
    }

    let update = move |st: &State| {
        let (enabled, channels, mic) = &*rows;
        let s = &st.stream;
        enabled.set_subtitle(&match (s.enabled, st.stream_running, &st.stream_error) {
            (false, _, _) => "Off".to_owned(),
            (true, true, _) => "On: record “Sintonia Stream” in OBS".to_owned(),
            (true, false, Some(e)) => format!("Not running: {e}"),
            (true, false, None) => "Starting…".to_owned(),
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
