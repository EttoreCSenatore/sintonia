//! Pages: Mixer, Headset, Equalizer, Routing (Microphone is in mic.rs).
//! Each builder returns the page and a closure that fills it from daemon state.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::glib;
use sintonia_ipc::{CallAction, Channel, EQ_BANDS_HZ, EQ_PRESETS, Request, Setting, State};

use crate::ctx::CtxRef;
use crate::i18n::{tr, trf};

pub type Updater = Box<dyn Fn(&State)>;
type StreamKey = (u32, String, Option<Channel>);
type LabelledRow = (adw::ActionRow, &'static str, fn(&Setting) -> bool);

const LEVELS: [&str; 4] = ["Off", "Low", "Medium", "High"];
/// A user just touched this control: don't overwrite it from state for a moment.
const GRACE: Duration = Duration::from_millis(1500);

fn group(title: &str, description: Option<&str>) -> adw::PreferencesGroup {
    let g = adw::PreferencesGroup::new();
    g.set_title(title);
    if let Some(d) = description {
        g.set_description(Some(d));
    }
    g
}

fn combo(title: &str, items: &[&str]) -> adw::ComboRow {
    let row = adw::ComboRow::new();
    row.set_title(title);
    row.set_model(Some(&gtk::StringList::new(items)));
    row
}

fn channel_index(ch: Channel) -> u32 {
    Channel::ALL.iter().position(|c| *c == ch).unwrap_or(0) as u32
}

fn channel_names() -> Vec<&'static str> {
    Channel::ALL.iter().map(|c| c.title()).collect()
}

// ------------------------------------------------------------------ Mixer

pub fn mixer(ctx: &CtxRef) -> (adw::PreferencesPage, Updater) {
    let page = adw::PreferencesPage::new();

    // ChatMix wheel: read-only indicator, the headset owns it.
    let wheel_group = group(
        "ChatMix",
        Some(tr(
            "Turn the wheel on the headset to balance Game and Chat.",
        )),
    );
    let wheel_row = adw::ActionRow::new();
    wheel_row.set_title(tr("Wheel"));
    let wheel = gtk::Scale::with_range(gtk::Orientation::Horizontal, -100.0, 100.0, 1.0);
    // Display only: the headset owns the wheel.
    wheel.set_can_target(false);
    wheel.set_focusable(false);
    wheel.set_draw_value(false);
    wheel.set_hexpand(true);
    wheel.set_width_request(280);
    wheel.add_mark(-100.0, gtk::PositionType::Bottom, Some("Game"));
    wheel.add_mark(0.0, gtk::PositionType::Bottom, None);
    wheel.add_mark(100.0, gtk::PositionType::Bottom, Some("Chat"));
    wheel_row.add_suffix(&wheel);
    wheel_group.add(&wheel_row);
    page.add(&wheel_group);

    // Channels.
    let channels_group = group(
        tr("Channels"),
        Some(tr(
            "Apps play into these outputs. Pick “Sintonia Chat” as the output of your voice app.",
        )),
    );
    struct ChannelRow {
        row: adw::ActionRow,
        scale: gtk::Scale,
        mute: gtk::ToggleButton,
        touched: Rc<Cell<Option<Instant>>>,
    }
    let mut rows = Vec::new();
    for ch in Channel::ALL {
        let row = adw::ActionRow::new();
        row.set_title(ch.title());
        let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 150.0, 1.0);
        // Fixed width so all channel sliders line up.
        scale.set_hexpand(false);
        scale.set_width_request(340);
        scale.set_draw_value(true);
        scale.set_value_pos(gtk::PositionType::Left);
        scale.set_digits(0);
        scale.add_mark(100.0, gtk::PositionType::Bottom, None);
        let mute = gtk::ToggleButton::new();
        mute.set_icon_name("audio-volume-high-symbolic");
        mute.set_valign(gtk::Align::Center);
        mute.set_tooltip_text(Some(tr("Mute")));
        mute.add_css_class("flat");
        let touched = Rc::new(Cell::new(None));
        {
            let (ctx, touched) = (ctx.clone(), touched.clone());
            scale.connect_value_changed(move |s| {
                if ctx.updating.get() {
                    return;
                }
                touched.set(Some(Instant::now()));
                ctx.send(Request::SetVolume {
                    channel: ch,
                    volume: s.value().round() as u8,
                });
            });
        }
        {
            let ctx = ctx.clone();
            mute.connect_toggled(move |b| {
                b.set_icon_name(if b.is_active() {
                    "audio-volume-muted-symbolic"
                } else {
                    "audio-volume-high-symbolic"
                });
                ctx.send(Request::SetMute {
                    channel: ch,
                    mute: b.is_active(),
                });
            });
        }
        row.add_suffix(&scale);
        row.add_suffix(&mute);
        channels_group.add(&row);
        rows.push((
            ch,
            ChannelRow {
                row,
                scale,
                mute,
                touched,
            },
        ));
    }
    page.add(&channels_group);

    // Spatial audio (Sonar's "Spatial Audio" on the Game channel).
    let spatial_group = group(
        tr("Spatial audio"),
        Some(tr(
            "Games that output 7.1 are placed around your head with an HRTF (MIT KEMAR), so you can tell front from back; stereo games are widened. Turning it on or off restarts the Game channel for a moment.",
        )),
    );
    let surround = adw::SwitchRow::new();
    surround.set_title(tr("Virtual 7.1 surround on Game"));
    spatial_group.add(&surround);
    page.add(&spatial_group);
    let (stream_group, stream_update) = crate::stream::group(ctx);
    page.add(&stream_group);
    {
        let ctx = ctx.clone();
        surround.connect_active_notify(move |r| {
            ctx.send(Request::SetSurround { on: r.is_active() });
        });
    }

    // Streams currently playing.
    let streams_group = group(
        tr("Playing now"),
        Some(tr("Move an app to another channel. “Always” remembers it.")),
    );
    let empty = adw::ActionRow::new();
    empty.set_title(tr("Nothing is playing"));
    empty.add_css_class("dim-label");
    streams_group.add(&empty);
    page.add(&streams_group);
    let stream_rows: Rc<RefCell<Vec<adw::ActionRow>>> = Rc::default();
    let last_streams: Rc<RefCell<Vec<StreamKey>>> = Rc::default();

    let ctx = ctx.clone();
    let update = move |st: &State| {
        stream_update(st);
        surround.set_active(st.surround);
        surround.set_sensitive(st.surround_available || st.surround);
        surround.set_subtitle(if !st.surround_available {
            tr("Needs HRTF data: install libmysofa")
        } else if st.surround {
            tr("On: Game is a 7.1 output")
        } else {
            tr("Off")
        });
        let (game, chat) = st
            .status
            .map(|s| (s.chatmix_game, s.chatmix_chat))
            .unwrap_or((100, 100));
        wheel.set_value(chat as f64 - game as f64);
        wheel_row.set_subtitle(&format!("Game {game}% · Chat {chat}%"));

        for (ch, r) in &rows {
            let Some((_, c)) = st.channels.iter().find(|(c, _)| c == ch) else {
                continue;
            };
            let recent = r.touched.get().is_some_and(|t| t.elapsed() < GRACE);
            if !recent {
                r.scale.set_value(c.volume as f64);
            }
            r.mute.set_active(c.mute);
            r.mute.set_icon_name(if c.mute {
                "audio-volume-muted-symbolic"
            } else {
                "audio-volume-high-symbolic"
            });
            let sub = if matches!(ch, Channel::Game | Channel::Chat) && c.wheel < 100 {
                trf("Wheel lowers it to {level}%", &[("level", &c.wheel)])
            } else {
                String::new()
            };
            r.row.set_subtitle(&sub);
        }

        // Rebuild the stream list only when it changed.
        let now: Vec<_> = st
            .streams
            .iter()
            .map(|s| (s.index, s.app.clone(), s.channel))
            .collect();
        if *last_streams.borrow() == now {
            return;
        }
        *last_streams.borrow_mut() = now;
        for row in stream_rows.borrow_mut().drain(..) {
            streams_group.remove(&row);
        }
        empty.set_visible(st.streams.is_empty());
        for s in &st.streams {
            let row = adw::ActionRow::new();
            row.set_title(&glib::markup_escape_text(&s.app));
            let mut names = channel_names();
            // Only says where the app is now: not a place to send it to.
            if s.channel.is_none() {
                names.push(tr("Outside Sintonia"));
            }
            let drop = gtk::DropDown::from_strings(&names);
            drop.set_valign(gtk::Align::Center);
            drop.set_selected(
                s.channel
                    .map(channel_index)
                    .unwrap_or(Channel::ALL.len() as u32),
            );
            let index = s.index;
            {
                let ctx = ctx.clone();
                drop.connect_selected_notify(move |d| {
                    if let Some(ch) = Channel::ALL.get(d.selected() as usize) {
                        ctx.send(Request::MoveStream {
                            index,
                            channel: *ch,
                        });
                    }
                });
            }
            let always = gtk::Button::with_label(tr("Always"));
            always.set_valign(gtk::Align::Center);
            always.add_css_class("flat");
            always.set_tooltip_text(Some(tr("Always send this app to the selected channel")));
            {
                let (ctx, drop, app) = (ctx.clone(), drop.clone(), s.app.to_lowercase());
                always.connect_clicked(move |_| {
                    if let Some(ch) = Channel::ALL.get(drop.selected() as usize) {
                        ctx.send(Request::AddRoute {
                            pattern: app.clone(),
                            channel: *ch,
                        });
                        ctx.toast(&trf(
                            "“{app}” will always play on {channel}",
                            &[("app", &app), ("channel", &ch.title())],
                        ));
                    }
                });
            }
            always.set_sensitive(s.channel.is_some());
            {
                let always = always.clone();
                drop.connect_selected_notify(move |d| {
                    always.set_sensitive((d.selected() as usize) < Channel::ALL.len());
                });
            }
            row.add_suffix(&drop);
            row.add_suffix(&always);
            streams_group.add(&row);
            stream_rows.borrow_mut().push(row);
        }
    };
    (page, Box::new(update))
}

// ---------------------------------------------------------------- Headset

pub fn headset(ctx: &CtxRef) -> (adw::PreferencesPage, Updater) {
    let page = adw::PreferencesPage::new();

    let status = group(tr("Status"), None);
    let battery = adw::ActionRow::new();
    battery.set_title(tr("Battery"));
    let battery_bar = gtk::LevelBar::for_interval(0.0, 100.0);
    battery_bar.set_valign(gtk::Align::Center);
    battery_bar.set_width_request(160);
    battery.add_suffix(&battery_bar);
    let model = adw::ActionRow::new();
    model.set_title(tr("Headset"));
    status.add(&model);
    status.add(&battery);
    page.add(&status);

    let note = tr(
        "The headset can’t report these back, so Sintonia shows what it last set and restores it whenever the headset turns on.",
    );
    let sound = group(tr("Sound"), Some(note));
    let sidetone = combo(tr("Sidetone"), &LEVELS.map(tr));
    sidetone.set_subtitle(tr("Hear your own voice"));
    let limiter = adw::SwitchRow::new();
    limiter.set_title(tr("Volume limiter"));
    limiter.set_subtitle(tr("Caps the maximum volume"));
    sound.add(&sidetone);
    sound.add(&limiter);
    page.add(&sound);

    let mic = group(tr("Microphone"), None);
    let mic_volume = adw::SpinRow::with_range(0.0, 7.0, 1.0);
    mic_volume.set_title(tr("Mic volume"));
    mic_volume.set_subtitle(tr("Hardware gain, 0–7"));
    let mic_led = combo(tr("Mute light brightness"), &LEVELS.map(tr));
    mic.add(&mic_volume);
    mic.add(&mic_led);
    page.add(&mic);

    let power = group(tr("Power and Bluetooth"), None);
    let auto_off = adw::SpinRow::with_range(0.0, 90.0, 5.0);
    auto_off.set_title(tr("Turn off after"));
    auto_off.set_subtitle(tr("Minutes without sound, 0 = never"));
    let bt_power = adw::SwitchRow::new();
    bt_power.set_title(tr("Bluetooth on at power-up"));
    let bt_call = combo(
        tr("During Bluetooth calls"),
        &[tr("Do nothing"), tr("Lower game by 12 dB"), tr("Mute game")],
    );
    power.add(&auto_off);
    power.add(&bt_power);
    power.add(&bt_call);
    page.add(&power);

    // Handlers.
    let send = {
        let ctx = ctx.clone();
        move |setting: Setting| ctx.send(Request::Set { setting })
    };
    {
        let send = send.clone();
        sidetone.connect_selected_notify(move |r| send(Setting::Sidetone(r.selected() as u8)));
    }
    {
        let send = send.clone();
        limiter.connect_active_notify(move |r| send(Setting::VolumeLimiter(r.is_active())));
    }
    {
        let send = send.clone();
        mic_volume.connect_value_notify(move |r| send(Setting::MicVolume(r.value() as u8)));
    }
    {
        let send = send.clone();
        mic_led
            .connect_selected_notify(move |r| send(Setting::MicLedBrightness(r.selected() as u8)));
    }
    {
        let send = send.clone();
        auto_off.connect_value_notify(move |r| send(Setting::AutoOff(r.value() as u8)));
    }
    {
        let send = send.clone();
        bt_power.connect_active_notify(move |r| send(Setting::BluetoothOnPower(r.is_active())));
    }
    bt_call.connect_selected_notify(move |r| {
        send(Setting::BluetoothCallAction(match r.selected() {
            1 => CallAction::LowerVolume,
            2 => CallAction::MuteGame,
            _ => CallAction::Nothing,
        }))
    });

    // Rows for settings Sintonia has not set yet say so, instead of
    // pretending the headset is at Off/0.
    let labelled: Vec<LabelledRow> = vec![
        (sidetone.clone().upcast(), tr("Hear your own voice"), |s| {
            matches!(s, Setting::Sidetone(_))
        }),
        (
            limiter.clone().upcast(),
            tr("Caps the maximum volume"),
            |s| matches!(s, Setting::VolumeLimiter(_)),
        ),
        (
            mic_volume.clone().upcast(),
            tr("Hardware gain, 0–7"),
            |s| matches!(s, Setting::MicVolume(_)),
        ),
        (mic_led.clone().upcast(), "", |s| {
            matches!(s, Setting::MicLedBrightness(_))
        }),
        (
            auto_off.clone().upcast(),
            tr("Minutes without sound, 0 = never"),
            |s| matches!(s, Setting::AutoOff(_)),
        ),
        (bt_power.clone().upcast(), "", |s| {
            matches!(s, Setting::BluetoothOnPower(_))
        }),
        (bt_call.clone().upcast(), "", |s| {
            matches!(s, Setting::BluetoothCallAction(_))
        }),
    ];
    let update = move |st: &State| {
        for (row, base, is_kind) in &labelled {
            let set = st.settings.iter().any(is_kind);
            let text = match (set, base.is_empty()) {
                (true, _) => base.to_string(),
                (false, true) => tr("Not set yet: the headset keeps its own value").to_string(),
                (false, false) => format!("{base} · {}", tr("not set yet")),
            };
            row.set_subtitle(&text);
        }
        model.set_subtitle(st.device.as_deref().unwrap_or(tr("Dongle not found")));
        match st.status {
            Some(s) if s.connected => {
                battery.set_subtitle(&format!(
                    "{}%{}",
                    s.battery,
                    if s.charging { tr(", charging") } else { "" }
                ));
                battery_bar.set_value(s.battery as f64);
                battery_bar.set_visible(true);
            }
            Some(_) => {
                battery.set_subtitle(tr("Headset is off or out of range"));
                battery_bar.set_visible(false);
            }
            None => {
                battery.set_subtitle(tr("Unknown"));
                battery_bar.set_visible(false);
            }
        }
        for s in &st.settings {
            match *s {
                Setting::Sidetone(v) => sidetone.set_selected(v as u32),
                Setting::VolumeLimiter(v) => limiter.set_active(v),
                Setting::MicVolume(v) => mic_volume.set_value(v as f64),
                Setting::MicLedBrightness(v) => mic_led.set_selected(v as u32),
                Setting::AutoOff(v) => auto_off.set_value(v as f64),
                Setting::BluetoothOnPower(v) => bt_power.set_active(v),
                Setting::BluetoothCallAction(a) => bt_call.set_selected(a as u32),
                Setting::Equalizer(_) => {}
            }
        }
    };
    (page, Box::new(update))
}

// -------------------------------------------------------------- Equalizer

pub fn equalizer(ctx: &CtxRef) -> (adw::PreferencesPage, Updater) {
    let page = adw::PreferencesPage::new();
    let channel_update = crate::channel_eq::build(ctx, &page);
    let eq_group = group(
        tr("Headset equalizer (on the headset)"),
        Some(tr(
            "Runs inside the headset itself, on top of the channel EQ. Steps of 1 dB.",
        )),
    );
    let mut names: Vec<&str> = EQ_PRESETS.iter().map(|(n, _)| *n).collect();
    names.push(tr("Custom"));
    let preset = combo(tr("Preset"), &names);
    eq_group.add(&preset);

    let bands = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bands.set_homogeneous(true);
    bands.set_margin_top(12);
    bands.set_margin_bottom(12);
    let mut scales = Vec::new();
    for hz in EQ_BANDS_HZ {
        let col = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let scale = gtk::Scale::with_range(gtk::Orientation::Vertical, -10.0, 10.0, 1.0);
        scale.set_inverted(true);
        scale.set_value(0.0);
        scale.set_height_request(220);
        scale.set_draw_value(true);
        scale.set_value_pos(gtk::PositionType::Top);
        scale.set_digits(0);
        scale.add_mark(0.0, gtk::PositionType::Right, None);
        let label = gtk::Label::new(Some(&if hz >= 1000 {
            format!("{}k", hz / 1000)
        } else {
            hz.to_string()
        }));
        label.add_css_class("caption");
        col.append(&scale);
        col.append(&label);
        bands.append(&col);
        scales.push(scale);
    }
    eq_group.add(&bands);
    let reset = gtk::Button::with_label(tr("Reset to flat"));
    reset.set_halign(gtk::Align::End);
    reset.add_css_class("flat");
    eq_group.add(&reset);
    page.add(&eq_group);

    let scales = Rc::new(scales);
    let touched: Rc<Cell<Option<Instant>>> = Rc::default();
    // Debounce: send once the sliders stop moving.
    let generation = Rc::new(Cell::new(0u64));
    let values = {
        let scales = scales.clone();
        move || -> [f32; 10] {
            let mut g = [0.0; 10];
            for (o, s) in g.iter_mut().zip(scales.iter()) {
                *o = s.value().round() as f32;
            }
            g
        }
    };
    let schedule = {
        let (ctx, generation, values) = (ctx.clone(), generation.clone(), values.clone());
        Rc::new(move || {
            let id = generation.get() + 1;
            generation.set(id);
            let (ctx, generation, values) = (ctx.clone(), generation.clone(), values.clone());
            glib::timeout_add_local_once(Duration::from_millis(250), move || {
                if generation.get() == id {
                    ctx.send(Request::Set {
                        setting: Setting::Equalizer(values()),
                    });
                }
            });
        })
    };
    let match_preset = {
        let values = values.clone();
        move || -> u32 {
            let v = values();
            EQ_PRESETS
                .iter()
                .position(|(_, g)| g.iter().map(|x| x.round()).eq(v.iter().copied()))
                .unwrap_or(EQ_PRESETS.len()) as u32
        }
    };
    // Set by code (preset/reset/state) rather than the user.
    let setting_scales = Rc::new(Cell::new(false));
    for scale in scales.iter() {
        let (ctx, schedule, touched, preset, match_preset, setting_scales) = (
            ctx.clone(),
            schedule.clone(),
            touched.clone(),
            preset.clone(),
            match_preset.clone(),
            setting_scales.clone(),
        );
        scale.connect_value_changed(move |_| {
            if ctx.updating.get() || setting_scales.get() {
                return;
            }
            touched.set(Some(Instant::now()));
            let idx = match_preset();
            if preset.selected() != idx {
                setting_scales.set(true);
                preset.set_selected(idx);
                setting_scales.set(false);
            }
            schedule();
        });
    }
    let set_all = {
        let (scales, setting_scales) = (scales.clone(), setting_scales.clone());
        Rc::new(move |gains: &[f32; 10]| {
            setting_scales.set(true);
            for (s, g) in scales.iter().zip(gains) {
                s.set_value(*g as f64);
            }
            setting_scales.set(false);
        })
    };
    {
        let (ctx, set_all, schedule, setting_scales) = (
            ctx.clone(),
            set_all.clone(),
            schedule.clone(),
            setting_scales.clone(),
        );
        preset.connect_selected_notify(move |p| {
            if ctx.updating.get() || setting_scales.get() {
                return;
            }
            if let Some((_, gains)) = EQ_PRESETS.get(p.selected() as usize) {
                set_all(gains);
                schedule();
            }
        });
    }
    {
        let preset = preset.clone();
        reset.connect_clicked(move |_| preset.set_selected(0));
    }

    let update = move |st: &State| {
        channel_update(st);
        if touched.get().is_some_and(|t| t.elapsed() < GRACE) {
            return;
        }
        let gains = st.settings.iter().find_map(|s| match s {
            Setting::Equalizer(g) => Some(*g),
            _ => None,
        });
        match gains {
            Some(g) => {
                set_all(&g);
                preset.set_selected(match_preset());
                preset.set_subtitle("");
            }
            None => preset.set_subtitle(tr("Not set yet: the headset keeps its own EQ")),
        }
    };
    (page, Box::new(update))
}

// ---------------------------------------------------------------- Routing

pub fn routing(ctx: &CtxRef) -> (adw::PreferencesPage, Updater) {
    let page = adw::PreferencesPage::new();
    let add_group = group(
        tr("New rule"),
        Some(tr(
            "Apps whose name contains this text go to the chosen channel as soon as they start playing.",
        )),
    );
    let entry = adw::EntryRow::new();
    entry.set_title(tr("App name contains…"));
    let channel = gtk::DropDown::from_strings(&channel_names());
    channel.set_valign(gtk::Align::Center);
    let add = gtk::Button::from_icon_name("list-add-symbolic");
    add.set_valign(gtk::Align::Center);
    add.set_tooltip_text(Some(tr("Add rule")));
    add.add_css_class("suggested-action");
    entry.add_suffix(&channel);
    entry.add_suffix(&add);
    add_group.add(&entry);
    page.add(&add_group);

    let submit = {
        let (ctx, entry, channel) = (ctx.clone(), entry.clone(), channel.clone());
        move || {
            let pattern = entry.text().trim().to_lowercase();
            if pattern.is_empty() {
                return;
            }
            let ch = Channel::ALL[channel.selected() as usize];
            ctx.send(Request::AddRoute {
                pattern,
                channel: ch,
            });
            entry.set_text("");
        }
    };
    {
        let submit = submit.clone();
        add.connect_clicked(move |_| submit());
    }
    entry.connect_entry_activated(move |_| submit());

    let rules = group(tr("Rules"), Some(tr("The first matching rule wins.")));
    page.add(&rules);
    let rows: Rc<RefCell<Vec<adw::ActionRow>>> = Rc::default();
    let last: Rc<RefCell<Vec<(String, Channel)>>> = Rc::default();
    let ctx = ctx.clone();
    let update = move |st: &State| {
        if *last.borrow() == st.routes {
            return;
        }
        *last.borrow_mut() = st.routes.clone();
        for row in rows.borrow_mut().drain(..) {
            rules.remove(&row);
        }
        for (pattern, ch) in &st.routes {
            let row = adw::ActionRow::new();
            row.set_title(&glib::markup_escape_text(pattern));
            row.set_subtitle(&format!("→ {}", ch.title()));
            let remove = gtk::Button::from_icon_name("user-trash-symbolic");
            remove.set_valign(gtk::Align::Center);
            remove.add_css_class("flat");
            remove.set_tooltip_text(Some(tr("Remove rule")));
            {
                let (ctx, pattern) = (ctx.clone(), pattern.clone());
                remove.connect_clicked(move |_| {
                    ctx.send(Request::RemoveRoute {
                        pattern: pattern.clone(),
                    })
                });
            }
            row.add_suffix(&remove);
            rules.add(&row);
            rows.borrow_mut().push(row);
        }
    };
    (page, Box::new(update))
}
