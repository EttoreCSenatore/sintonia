//! Sonar-style parametric EQ editor, one EQ per channel and one for the
//! mic, with a live frequency-response curve. Values are sent (debounced)
//! as you edit.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use adw::prelude::*;
use gtk::{gio, glib};
use sintonia_ipc::eq::{BAND_COUNT, builtin_presets};
use sintonia_ipc::{Band, Channel, ChannelEq, FilterKind, Request, State};

use crate::ctx::CtxRef;
use crate::i18n::{tr, trf};
use crate::pages::Updater;

const GRACE: Duration = Duration::from_millis(1500);
const DB_RANGE: f64 = 15.0;

struct BandRow {
    row: adw::ActionRow,
    on: gtk::CheckButton,
    kind: gtk::DropDown,
    freq: gtk::SpinButton,
    gain: gtk::SpinButton,
    q: gtk::SpinButton,
}

const INTRO: &str = "A parametric EQ for each channel and for your mic, like Sonar’s. Runs on your computer and changes live.";

/// What the editor edits: a channel, or Sintonia Mic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Ch(Channel),
    Mic,
}

impl Target {
    const ALL: [Target; 5] = [
        Target::Ch(Channel::Game),
        Target::Ch(Channel::Chat),
        Target::Ch(Channel::Media),
        Target::Ch(Channel::Aux),
        Target::Mic,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Target::Ch(c) => c.as_str(),
            Target::Mic => "mic",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Target::Ch(c) => c.title(),
            Target::Mic => tr("Mic"),
        }
    }

    fn parse(s: &str) -> Option<Target> {
        Target::ALL
            .into_iter()
            .find(|t| t.as_str() == s.to_ascii_lowercase())
    }
}

fn eq_of(st: &State, target: Target) -> Option<&ChannelEq> {
    match target {
        Target::Ch(ch) => st.eq.iter().find(|(c, _)| *c == ch).map(|(_, eq)| eq),
        Target::Mic => Some(&st.mic_eq),
    }
}

struct Editor {
    ctx: CtxRef,
    group: adw::PreferencesGroup,
    picker: adw::ToggleGroup,
    /// The user chose a channel; until then follow where audio is playing.
    user_picked: Cell<bool>,
    /// The picker is being changed by code, not by the user.
    auto_switching: Cell<bool>,
    channel: Cell<Target>,
    eq: RefCell<ChannelEq>,
    /// Filling widgets from code: their handlers must not react.
    filling: Cell<bool>,
    touched: Cell<Option<Instant>>,
    generation: Cell<u64>,
    /// An edit waiting to be sent, for the channel it was made on.
    pending: RefCell<Option<(Target, ChannelEq)>>,
    user_presets: RefCell<Vec<(String, ChannelEq)>>,
    enabled: adw::SwitchRow,
    preset: adw::ComboRow,
    preset_names: RefCell<Vec<String>>,
    delete: gtk::Button,
    preamp: adw::SpinRow,
    curve: gtk::DrawingArea,
    bands: Vec<BandRow>,
}

fn spin(min: f64, max: f64, step: f64, digits: u32, width: i32) -> gtk::SpinButton {
    let s = gtk::SpinButton::with_range(min, max, step);
    s.set_digits(digits);
    s.set_width_chars(width);
    s.set_valign(gtk::Align::Center);
    s
}

impl Editor {
    fn all_presets(&self) -> Vec<(String, ChannelEq)> {
        builtin_presets()
            .into_iter()
            .map(|(n, e)| (n.to_owned(), e))
            .chain(self.user_presets.borrow().iter().cloned())
            .collect()
    }

    /// Rebuild the preset list (built-in + saved + tr("Custom")).
    fn reload_presets(&self) {
        let mut names: Vec<String> = self.all_presets().into_iter().map(|(n, _)| n).collect();
        names.push(tr("Custom").into());
        if *self.preset_names.borrow() == names {
            return;
        }
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        self.filling.set(true);
        self.preset.set_model(Some(&gtk::StringList::new(&refs)));
        self.filling.set(false);
        *self.preset_names.borrow_mut() = names;
    }

    /// Show `self.eq` in the widgets.
    fn fill(&self) {
        self.filling.set(true);
        let eq = self.eq.borrow();
        self.enabled.set_active(eq.enabled);
        self.preamp.set_value(eq.preamp as f64);
        for (r, b) in self.bands.iter().zip(&eq.bands) {
            r.on.set_active(b.enabled);
            r.kind.set_selected(
                FilterKind::ALL
                    .iter()
                    .position(|k| *k == b.kind)
                    .unwrap_or(0) as u32,
            );
            r.freq.set_value(b.freq as f64);
            r.gain.set_value(b.gain as f64);
            r.q.set_value(b.q as f64);
            Self::style_row(r, b);
        }
        drop(eq);
        self.select_matching_preset();
        self.filling.set(false);
        self.curve.queue_draw();
    }

    fn style_row(r: &BandRow, b: &Band) {
        for w in [
            r.kind.upcast_ref::<gtk::Widget>(),
            r.freq.upcast_ref(),
            r.q.upcast_ref(),
        ] {
            w.set_sensitive(b.enabled);
        }
        r.gain.set_sensitive(b.enabled && b.kind.uses_gain());
        r.row.set_subtitle(if b.enabled { "" } else { tr("Off") });
    }

    fn select_matching_preset(&self) {
        let eq = self.eq.borrow();
        let presets = self.all_presets();
        let idx = presets
            .iter()
            .position(|(_, p)| *p == *eq)
            .unwrap_or(presets.len());
        let user = idx >= builtin_presets().len() && idx < presets.len();
        self.preset.set_selected(idx as u32);
        self.delete.set_visible(user);
    }

    /// Read the widgets into `self.eq`, redraw, and send after a short pause.
    fn edited(self: &Rc<Self>) {
        if self.filling.get() || self.ctx.updating.get() {
            return;
        }
        self.user_picked.set(true); // don't move away from what is being edited
        {
            let mut eq = self.eq.borrow_mut();
            eq.enabled = self.enabled.is_active();
            eq.preamp = self.preamp.value() as f32;
            for (r, b) in self.bands.iter().zip(eq.bands.iter_mut()) {
                *b = Band {
                    enabled: r.on.is_active(),
                    kind: FilterKind::ALL[r.kind.selected() as usize],
                    freq: r.freq.value() as f32,
                    gain: r.gain.value() as f32,
                    q: r.q.value() as f32,
                };
                Self::style_row(r, b);
            }
        }
        self.filling.set(true);
        self.select_matching_preset();
        self.filling.set(false);
        self.curve.queue_draw();
        self.schedule_send(Duration::from_millis(120));
    }

    fn schedule_send(self: &Rc<Self>, delay: Duration) {
        self.touched.set(Some(Instant::now()));
        *self.pending.borrow_mut() = Some((self.channel.get(), self.eq.borrow().clone()));
        let id = self.generation.get() + 1;
        self.generation.set(id);
        let me = self.clone();
        glib::timeout_add_local_once(delay, move || {
            if me.generation.get() == id {
                me.send_pending();
            }
        });
    }

    fn send_pending(&self) {
        let Some((target, eq)) = self.pending.borrow_mut().take() else {
            return;
        };
        // Coming back to this channel must show the edit at once.
        if let Some(st) = self.ctx.last_state.borrow_mut().as_mut() {
            match target {
                Target::Ch(ch) => {
                    if let Some((_, e)) = st.eq.iter_mut().find(|(c, _)| *c == ch) {
                        *e = eq.clone();
                    }
                }
                Target::Mic => st.mic_eq = eq.clone(),
            }
        }
        self.ctx.send(match target {
            Target::Ch(channel) => Request::SetEq { channel, eq },
            Target::Mic => Request::SetMicEq { eq },
        });
    }

    /// The user picked another channel: finish the edit on the old one, then
    /// show the new one's EQ right away, so nothing crosses over.
    fn switch_to(self: &Rc<Self>, target: Target) {
        // Numbers typed but not confirmed yet count as edits.
        self.preamp.update();
        for r in &self.bands {
            for s in [&r.freq, &r.gain, &r.q] {
                s.update();
            }
        }
        self.send_pending();
        self.channel.set(target);
        self.touched.set(None); // take the next state as-is
        let eq = self
            .ctx
            .last_state
            .borrow()
            .as_ref()
            .and_then(|st| eq_of(st, target).cloned());
        if let Some(eq) = eq {
            *self.eq.borrow_mut() = eq;
            self.fill();
        }
    }

    fn load(self: &Rc<Self>, eq: ChannelEq) {
        *self.eq.borrow_mut() = eq.normalized();
        self.fill();
        self.schedule_send(Duration::ZERO);
    }

    /// Say what plays where, and open on a channel that has audio.
    fn show_playing(&self, st: &State) {
        let apps_on = |ch: Channel| -> Vec<&str> {
            st.streams
                .iter()
                .filter(|s| s.channel == Some(ch))
                .map(|s| s.app.as_str())
                .collect()
        };
        if !self.user_picked.get()
            && let Target::Ch(current) = self.channel.get()
            && apps_on(current).is_empty()
            && let Some(ch) = Channel::ALL.into_iter().find(|c| !apps_on(*c).is_empty())
        {
            self.auto_switching.set(true);
            self.picker.set_active_name(Some(ch.as_str()));
            self.auto_switching.set(false);
        }
        let current = match self.channel.get() {
            Target::Ch(c) => c,
            Target::Mic => {
                let status = if st.mic_running {
                    tr("Editing the mic EQ: it changes what others hear from Sintonia Mic.")
                } else {
                    tr(
                        "Editing the mic EQ. Sintonia Mic is off (see the Microphone page), so it has no effect yet.",
                    )
                };
                self.group
                    .set_description(Some(&format!("{}\n{status}", tr(INTRO))));
                return;
            }
        };
        for ch in Channel::ALL {
            if let Some(t) = self.picker.toggle_by_name(ch.as_str()) {
                let busy = !apps_on(ch).is_empty();
                t.set_label(Some(&if busy {
                    format!("{} ♪", ch.title())
                } else {
                    ch.title().to_owned()
                }));
                t.set_tooltip(&if busy {
                    trf("Playing: {apps}", &[("apps", &apps_on(ch).join(", "))])
                } else {
                    tr("Nothing playing").into()
                });
            }
        }
        let here = apps_on(current);
        let elsewhere: Vec<String> = Channel::ALL
            .into_iter()
            .filter(|c| *c != current && !apps_on(*c).is_empty())
            .map(|c| {
                trf(
                    "{apps} on {channel}",
                    &[("apps", &apps_on(c).join(", ")), ("channel", &c.title())],
                )
            })
            .collect();
        let status = match (here.is_empty(), elsewhere.is_empty()) {
            (false, _) => trf(
                "Editing {channel}, where {apps} is playing.",
                &[("channel", &current.title()), ("apps", &here.join(", "))],
            ),
            (true, false) => trf(
                "Nothing is playing on {channel} right now, so you won’t hear changes. Playing: {apps}.",
                &[
                    ("channel", &current.title()),
                    ("apps", &elsewhere.join("; ")),
                ],
            ),
            (true, true) => tr("Nothing is playing right now.").into(),
        };
        self.group
            .set_description(Some(&format!("{}\n{status}", tr(INTRO))));
    }

    fn update(&self, st: &State) {
        self.show_playing(st);
        let presets: Vec<(String, ChannelEq)> = st.eq_presets.clone();
        if *self.user_presets.borrow() != presets {
            *self.user_presets.borrow_mut() = presets;
            self.reload_presets();
            self.filling.set(true);
            self.select_matching_preset();
            self.filling.set(false);
        }
        if self.touched.get().is_some_and(|t| t.elapsed() < GRACE) {
            return;
        }
        let Some(eq) = eq_of(st, self.channel.get()) else {
            return;
        };
        if *eq != *self.eq.borrow() {
            *self.eq.borrow_mut() = eq.clone();
            self.fill();
        }
    }

    fn draw(&self, cr: &gtk::cairo::Context, w: i32, h: i32) {
        let (w, h) = (w as f64, h as f64);
        let (left, right, top, bottom) = (34.0, 8.0, 8.0, 18.0);
        let (pw, ph) = (w - left - right, h - top - bottom);
        let x_of = |f: f64| left + pw * (f / 20.0).log10() / 3.0; // 20 Hz .. 20 kHz
        let y_of = |db: f64| {
            top + ph * (1.0 - (db.clamp(-DB_RANGE, DB_RANGE) + DB_RANGE) / (2.0 * DB_RANGE))
        };
        let fg = self.curve.color();
        let set =
            |a: f64| cr.set_source_rgba(fg.red() as f64, fg.green() as f64, fg.blue() as f64, a);

        cr.set_font_size(10.0);
        cr.set_line_width(1.0);
        for f in [
            20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0, 20000.0,
        ] {
            set(0.12);
            cr.move_to(x_of(f).round() + 0.5, top);
            cr.line_to(x_of(f).round() + 0.5, top + ph);
            let _ = cr.stroke();
            set(0.55);
            let label = if f >= 1000.0 {
                format!("{}k", f / 1000.0)
            } else {
                format!("{f}")
            };
            let ext = cr.text_extents(&label).map(|e| e.width()).unwrap_or(0.0);
            cr.move_to((x_of(f) - ext / 2.0).clamp(left, w - right - ext), h - 4.0);
            let _ = cr.show_text(&label);
        }
        for db in [-12.0, -6.0, 0.0, 6.0, 12.0] {
            set(if db == 0.0 { 0.3 } else { 0.12 });
            cr.move_to(left, y_of(db).round() + 0.5);
            cr.line_to(left + pw, y_of(db).round() + 0.5);
            let _ = cr.stroke();
            set(0.55);
            cr.move_to(2.0, y_of(db) + 3.5);
            let _ = cr.show_text(&format!("{db:+.0}"));
        }

        let eq = self.eq.borrow();
        let accent = (0.21, 0.52, 0.89);
        cr.set_line_width(2.0);
        cr.set_source_rgb(accent.0, accent.1, accent.2);
        let steps = (pw as usize).max(100);
        for i in 0..=steps {
            let f = 20.0 * 1000f64.powf(i as f64 / steps as f64);
            let (x, y) = (x_of(f), y_of(eq.response_db(f)));
            if i == 0 {
                cr.move_to(x, y)
            } else {
                cr.line_to(x, y)
            }
        }
        let _ = cr.stroke();
        if !eq.enabled {
            return;
        }
        for (i, b) in eq.bands.iter().enumerate().filter(|(_, b)| b.enabled) {
            let (x, y) = (x_of(b.freq as f64), y_of(eq.response_db(b.freq as f64)));
            cr.arc(x, y, 7.0, 0.0, std::f64::consts::TAU);
            cr.set_source_rgb(accent.0, accent.1, accent.2);
            let _ = cr.fill();
            cr.set_source_rgb(1.0, 1.0, 1.0);
            let n = (i + 1).to_string();
            let ext = cr.text_extents(&n).map(|e| e.width()).unwrap_or(0.0);
            cr.move_to(x - ext / 2.0 - 0.5, y + 3.5);
            let _ = cr.show_text(&n);
        }
    }
}

/// Add the channel EQ groups to `page`; returns its updater.
pub fn build(ctx: &CtxRef, page: &adw::PreferencesPage) -> Updater {
    let ed = build_editor(ctx, page);
    Box::new(move |st: &State| ed.update(st))
}

fn build_editor(ctx: &CtxRef, page: &adw::PreferencesPage) -> Rc<Editor> {
    // Title, status and target picker; the EQ rows go in `main` below.
    // (Non-row widgets always go below a group's list, hence two groups.)
    let head = adw::PreferencesGroup::new();
    head.set_title(tr("Parametric equalizer"));
    head.set_description(Some(tr(INTRO)));
    let main = adw::PreferencesGroup::new();
    let picker = adw::ToggleGroup::new();
    for t in Target::ALL {
        picker.add(
            adw::Toggle::builder()
                .label(t.title())
                .name(t.as_str())
                .build(),
        );
    }
    picker.set_active_name(Some(Channel::Game.as_str()));
    // For screenshots: open on another channel.
    let first = std::env::var("SINTONIA_EQ_CHANNEL")
        .ok()
        .and_then(|c| Target::parse(&c))
        .unwrap_or(Target::Ch(Channel::Game));
    picker.set_halign(gtk::Align::Center);
    head.add(&picker);
    page.add(&head);

    let enabled = adw::SwitchRow::new();
    enabled.set_title(tr("Equalizer on"));
    let preset = adw::ComboRow::new();
    preset.set_title(tr("Preset"));
    let delete = gtk::Button::from_icon_name("user-trash-symbolic");
    delete.set_tooltip_text(Some(tr("Delete this saved preset")));
    delete.set_valign(gtk::Align::Center);
    delete.add_css_class("flat");
    preset.add_suffix(&delete);

    let curve = gtk::DrawingArea::new();
    curve.set_content_height(190);
    curve.set_margin_top(8);
    curve.set_margin_bottom(8);

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    buttons.set_halign(gtk::Align::End);
    let save = gtk::Button::with_label(tr("Save as preset…"));
    let import = gtk::Button::with_label(tr("Import AutoEq…"));
    let export = gtk::Button::with_label(tr("Export…"));
    for b in [&import, &export, &save] {
        b.add_css_class("flat");
        buttons.append(b);
    }
    let preamp = adw::SpinRow::with_range(-30.0, 12.0, 0.5);
    preamp.set_title(tr("Preamp"));
    preamp.set_subtitle(tr(
        "dB before the filters; lower it when you boost, to avoid clipping",
    ));
    preamp.set_digits(1);

    main.add(&enabled);
    main.add(&preset);
    main.add(&curve);
    main.add(&buttons);
    main.add(&preamp);
    page.add(&main);

    let bands_group = adw::PreferencesGroup::new();
    bands_group.set_title(tr("Bands"));
    bands_group.set_description(Some(tr("Type · frequency (Hz) · gain (dB) · Q")));
    let kinds: Vec<&str> = FilterKind::ALL.iter().map(|k| tr(k.title())).collect();
    let mut bands = Vec::new();
    for i in 0..BAND_COUNT {
        let row = adw::ActionRow::new();
        let on = gtk::CheckButton::new();
        on.set_valign(gtk::Align::Center);
        on.set_tooltip_text(Some(tr("Use this band")));
        row.add_prefix(&on);
        let number = gtk::Label::new(Some(&(i + 1).to_string()));
        number.set_width_chars(2);
        number.set_xalign(1.0);
        row.add_prefix(&number);
        let kind = gtk::DropDown::from_strings(&kinds);
        kind.set_valign(gtk::Align::Center);
        kind.set_size_request(140, -1);
        let freq = spin(20.0, 20000.0, 1.0, 0, 5);
        let gain = spin(-20.0, 20.0, 0.5, 1, 4);
        let q = spin(0.1, 10.0, 0.05, 2, 4);
        for w in [
            kind.upcast_ref::<gtk::Widget>(),
            freq.upcast_ref(),
            gain.upcast_ref(),
            q.upcast_ref(),
        ] {
            row.add_suffix(w);
        }
        bands_group.add(&row);
        bands.push(BandRow {
            row,
            on,
            kind,
            freq,
            gain,
            q,
        });
    }
    page.add(&bands_group);

    let ed = Rc::new(Editor {
        ctx: ctx.clone(),
        group: head.clone(),
        picker: picker.clone(),
        user_picked: Cell::new(std::env::var_os("SINTONIA_EQ_CHANNEL").is_some()),
        auto_switching: Cell::new(false),
        channel: Cell::new(first),
        eq: RefCell::new(ChannelEq::default()),
        filling: Cell::new(false),
        touched: Cell::new(None),
        generation: Cell::new(0),
        pending: RefCell::new(None),
        user_presets: RefCell::new(Vec::new()),
        enabled,
        preset,
        preset_names: RefCell::new(Vec::new()),
        delete,
        preamp,
        curve,
        bands,
    });
    ed.reload_presets();
    ed.fill();
    picker.set_active_name(Some(first.as_str()));

    {
        let weak = Rc::downgrade(&ed);
        ed.curve.set_draw_func(move |_, cr, w, h| {
            if let Some(ed) = weak.upgrade() {
                ed.draw(cr, w, h);
            }
        });
    }
    // Widget handlers -> edited().
    let on_edit = {
        let weak = Rc::downgrade(&ed);
        move || {
            if let Some(ed) = weak.upgrade() {
                ed.edited();
            }
        }
    };
    {
        let f = on_edit.clone();
        ed.enabled.connect_active_notify(move |_| f());
    }
    {
        let f = on_edit.clone();
        ed.preamp.connect_value_notify(move |_| f());
    }
    for r in &ed.bands {
        let f = on_edit.clone();
        r.on.connect_toggled(move |_| f());
        let f = on_edit.clone();
        r.kind.connect_selected_notify(move |_| f());
        for s in [&r.freq, &r.gain, &r.q] {
            let f = on_edit.clone();
            s.connect_value_changed(move |_| f());
        }
    }
    {
        let weak = Rc::downgrade(&ed);
        ed.preset.connect_selected_notify(move |p| {
            let Some(ed) = weak.upgrade() else { return };
            if ed.filling.get() || ed.ctx.updating.get() {
                return;
            }
            if let Some((_, eq)) = ed.all_presets().get(p.selected() as usize) {
                ed.load(eq.clone());
            }
        });
    }
    {
        let weak = Rc::downgrade(&ed);
        picker.connect_active_name_notify(move |g| {
            let Some(ed) = weak.upgrade() else { return };
            if let Some(ch) = g.active_name().and_then(|n| Target::parse(&n)) {
                if ch == ed.channel.get() {
                    return;
                }
                if ed.auto_switching.get() {
                    // Called from update(), which then loads the EQ itself.
                    ed.channel.set(ch);
                    ed.touched.set(None);
                    return;
                }
                ed.user_picked.set(true);
                ed.switch_to(ch);
                if let Some(refresh) = ed.ctx.refresh.borrow().clone() {
                    refresh();
                }
            }
        });
    }
    {
        let weak = Rc::downgrade(&ed);
        ed.delete.connect_clicked(move |_| {
            let Some(ed) = weak.upgrade() else { return };
            let names = ed.all_presets();
            if let Some((name, _)) = names.get(ed.preset.selected() as usize) {
                ed.ctx.send(Request::DeleteEqPreset { name: name.clone() });
            }
        });
    }
    {
        let weak = Rc::downgrade(&ed);
        save.connect_clicked(move |button| {
            let Some(ed) = weak.upgrade() else { return };
            let entry = gtk::Entry::builder()
                .placeholder_text(tr("Preset name"))
                .activates_default(true)
                .build();
            let dialog = adw::AlertDialog::new(
                Some(tr("Save preset")),
                Some(tr(
                    "Saved presets are available on every channel and the mic.",
                )),
            );
            dialog.add_responses(&[("cancel", tr("Cancel")), ("save", tr("Save"))]);
            dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
            dialog.set_default_response(Some("save"));
            dialog.set_extra_child(Some(&entry));
            let ed2 = ed.clone();
            dialog.connect_response(Some("save"), move |_, _| {
                let name = entry.text().trim().to_owned();
                if !name.is_empty() {
                    ed2.ctx.send(Request::SaveEqPreset {
                        name,
                        eq: ed2.eq.borrow().clone(),
                    });
                }
            });
            dialog.present(Some(button));
        });
    }
    {
        let weak = Rc::downgrade(&ed);
        import.connect_clicked(move |button| {
            let Some(ed) = weak.upgrade() else { return };
            let dialog = gtk::FileDialog::builder()
                .title(tr("Import AutoEq / Equalizer APO file"))
                .build();
            let window = button.root().and_downcast::<gtk::Window>();
            dialog.open(window.as_ref(), gio::Cancellable::NONE, move |res| {
                let Ok(file) = res else { return };
                let text = file.path().map(std::fs::read_to_string);
                match text {
                    Some(Ok(t)) => match ChannelEq::from_autoeq(&t) {
                        Ok(eq) => ed.load(eq),
                        Err(e) => ed
                            .ctx
                            .toast(&trf("Can’t import: {error}", &[("error", &tr(&e))])),
                    },
                    _ => ed.ctx.toast(tr("Can’t read that file")),
                }
            });
        });
    }
    {
        let weak = Rc::downgrade(&ed);
        export.connect_clicked(move |button| {
            let Some(ed) = weak.upgrade() else { return };
            let name = format!("Sintonia {} ParametricEQ.txt", ed.channel.get().title());
            let dialog = gtk::FileDialog::builder()
                .title(tr("Export EQ"))
                .initial_name(name)
                .build();
            let window = button.root().and_downcast::<gtk::Window>();
            dialog.save(window.as_ref(), gio::Cancellable::NONE, move |res| {
                let Ok(file) = res else { return };
                let ok = file
                    .path()
                    .is_some_and(|p| std::fs::write(p, ed.eq.borrow().to_autoeq()).is_ok());
                ed.ctx.toast(if ok {
                    tr("EQ exported")
                } else {
                    tr("Can’t write that file")
                });
            });
        });
    }

    {
        let picker = picker.clone();
        *ctx.select_eq.borrow_mut() = Some(Rc::new(move |name: &str| {
            picker.set_active_name(Some(name));
        }));
    }
    ed
}

#[cfg(test)]
mod tests {
    use super::*;
    use sintonia_ipc::{Response, call};

    fn state() -> State {
        match call(&Request::GetState).unwrap() {
            Response::State(s) => s,
            other => panic!("{other:?}"),
        }
    }

    fn run_for(ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            while glib::MainContext::default().iteration(false) {}
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Talks to the service on XDG_RUNTIME_DIR and changes its EQ, so it only
    /// runs from the isolated test script.
    #[test]
    #[ignore = "run by scripts/teste-integracao.sh"]
    fn an_edit_stays_on_its_channel() {
        assert!(std::env::var_os("SINTONIA_ISOLATED").is_some());
        adw::init().expect("a display");
        let ctx = crate::ctx::Ctx::new(adw::ToastOverlay::new());
        let ed = build_editor(&ctx, &adw::PreferencesPage::new());
        let st = state();
        ed.update(&st);
        *ctx.last_state.borrow_mut() = Some(st);
        // By hand: it may have opened on a channel where something plays.
        ed.picker.set_active_name(Some("game"));
        // Edit Game, type another number without confirming it, and go to
        // Chat before the edit is sent.
        ed.bands[0].on.set_active(true);
        ed.bands[0].gain.set_value(5.0);
        ed.bands[1].gain.set_text("7");
        ed.picker.set_active_name(Some("chat"));
        assert_eq!(ed.bands[0].gain.value(), 0.0, "Chat's own EQ is shown");
        run_for(600);
        let st = state();
        let game = eq_of(&st, Target::Ch(Channel::Game)).unwrap();
        let chat = eq_of(&st, Target::Ch(Channel::Chat)).unwrap();
        assert_eq!((game.bands[0].gain, game.bands[1].gain), (5.0, 7.0));
        assert_eq!(*chat, ChannelEq::default());
        // Back to Game: the edit is there.
        ed.picker.set_active_name(Some("game"));
        assert_eq!(ed.bands[0].gain.value(), 5.0);
    }
}
