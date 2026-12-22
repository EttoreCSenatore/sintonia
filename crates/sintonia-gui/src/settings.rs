//! Settings dialog, modelled on OMEN Gaming Hub's: a gear in the header bar
//! opens it, sections are listed on the side (General, Audio,
//! Notifications, About).

use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use sintonia_ipc::app::LOW_BATTERY_RANGE;
use sintonia_ipc::{AppPatch, Request, autostart};

use crate::ctx::CtxRef;

pub const DOCS_URL: &str = "https://ettorecsenatore.github.io/sintonia/";
pub const REPO_URL: &str = "https://github.com/EttoreCSenatore/sintonia";

fn switch(title: &str, subtitle: &str, on: bool) -> adw::SwitchRow {
    let r = adw::SwitchRow::new();
    r.set_title(title);
    r.set_subtitle(subtitle);
    r.set_active(on);
    r
}

fn group(title: &str, description: Option<&str>) -> adw::PreferencesGroup {
    let g = adw::PreferencesGroup::new();
    g.set_title(title);
    g.set_description(description);
    g
}

fn page(title: &str, icon: &str) -> adw::PreferencesPage {
    let p = adw::PreferencesPage::new();
    p.set_title(title);
    p.set_name(Some(&title.to_lowercase()));
    p.set_icon_name(Some(icon));
    p
}

fn info_row(title: &str, value: &str) -> adw::ActionRow {
    let r = adw::ActionRow::new();
    r.set_title(title);
    r.set_subtitle(value);
    r.add_css_class("property");
    r
}

fn link_row(title: &str, subtitle: &str, url: &'static str) -> adw::ActionRow {
    let r = adw::ActionRow::new();
    r.set_title(title);
    r.set_subtitle(subtitle);
    r.set_activatable(true);
    r.add_suffix(&gtk::Image::from_icon_name("adw-external-link-symbolic"));
    r.connect_activated(move |row| {
        let window = row.root().and_downcast::<gtk::Window>();
        gtk::UriLauncher::new(url).launch(window.as_ref(), gtk::gio::Cancellable::NONE, |_| {});
    });
    r
}

/// Open the Settings dialog over `parent`, on `page` (general, audio,
/// notifications, about) if given.
pub fn open(ctx: &CtxRef, parent: &impl IsA<gtk::Widget>, page_name: Option<&str>) {
    // Without the service there is nothing real to show or change.
    let known = ctx.last_state.borrow().is_some();
    let st = ctx.last_state.borrow().clone().unwrap_or_default();
    let start_hidden = Rc::new(Cell::new(st.app.start_hidden));
    // Each row sends only its own value.
    let send = {
        let ctx = ctx.clone();
        Rc::new(move |change: &dyn Fn(&mut AppPatch)| {
            let mut patch = AppPatch::default();
            change(&mut patch);
            ctx.send(Request::SetApp { app: patch });
        })
    };

    let dialog = adw::PreferencesDialog::new();
    dialog.set_title("Settings");

    // General
    let general = page("General", "preferences-system-symbolic");
    let startup = group("Startup", None);
    let autostart_row = switch(
        "Start with the system",
        "Run the service and the tray icon when you log in",
        autostart::is_enabled(),
    );
    let hidden_row = switch(
        "Start minimized",
        "Only the tray icon appears at login, not the window",
        st.app.start_hidden,
    );
    {
        let (ctx, start_hidden) = (ctx.clone(), start_hidden.clone());
        autostart_row.connect_active_notify(move |r| {
            if let Err(e) = autostart::set(r.is_active(), start_hidden.get()) {
                ctx.toast(&format!("{e:#}"));
                r.set_active(autostart::is_enabled());
            }
        });
    }
    {
        let (send, ctx, start_hidden) = (send.clone(), ctx.clone(), start_hidden.clone());
        hidden_row.connect_active_notify(move |r| {
            let hidden = r.is_active();
            start_hidden.set(hidden);
            send(&|a| a.start_hidden = Some(hidden));
            if autostart::is_enabled()
                && let Err(e) = autostart::set(true, hidden)
            {
                ctx.toast(&format!("{e:#}"));
            }
        });
    }
    startup.add(&autostart_row);
    startup.add(&hidden_row);
    hidden_row.set_sensitive(known);
    general.add(&startup);
    let window_group = group("Window", None);
    let tray_row = switch(
        "Keep running in the tray",
        "Closing the window leaves Sintonia in the tray; quit from the tray menu",
        st.app.close_to_tray,
    );
    {
        let send = send.clone();
        tray_row.connect_active_notify(move |r| {
            let on = r.is_active();
            send(&|a| a.close_to_tray = Some(on));
        });
    }
    window_group.add(&tray_row);
    window_group.set_sensitive(known);
    general.add(&window_group);
    dialog.add(&general);

    // Audio
    let audio = page("Audio", "audio-speakers-symbolic");
    let defaults = group(
        "Default devices",
        Some("While Sintonia runs. When it stops, your previous defaults come back."),
    );
    let out_row = switch(
        "Sintonia Game as default output",
        "Apps that use the default output play on Game",
        st.app.make_default_output,
    );
    let in_row = switch(
        "Sintonia Mic as default input",
        "Apps that use the default input get the processed mic",
        st.app.make_default_input,
    );
    {
        let send = send.clone();
        out_row.connect_active_notify(move |r| {
            let on = r.is_active();
            send(&|a| a.make_default_output = Some(on));
        });
    }
    {
        let send = send.clone();
        in_row.connect_active_notify(move |r| {
            let on = r.is_active();
            send(&|a| a.make_default_input = Some(on));
        });
    }
    defaults.add(&out_row);
    defaults.add(&in_row);
    defaults.set_sensitive(known);
    audio.add(&defaults);
    dialog.add(&audio);

    // Notifications
    let notes = page("Notifications", "preferences-system-notifications-symbolic");
    let battery = group("Headset battery", None);
    let low_row = switch(
        "Low battery",
        "Warn when the battery drops to the level below, and again at 5 %",
        st.app.notify_low_battery,
    );
    let level =
        adw::SpinRow::with_range(LOW_BATTERY_RANGE.0 as f64, LOW_BATTERY_RANGE.1 as f64, 5.0);
    level.set_title("Warn at");
    level.set_subtitle("Percent");
    level.set_value(st.app.low_battery_percent as f64);
    level.set_sensitive(st.app.notify_low_battery);
    let charged_row = switch(
        "Fully charged",
        "Tell me when charging reaches 100 %",
        st.app.notify_charged,
    );
    {
        let (send, level) = (send.clone(), level.clone());
        low_row.connect_active_notify(move |r| {
            let on = r.is_active();
            level.set_sensitive(on);
            send(&|a| a.notify_low_battery = Some(on));
        });
    }
    {
        let send = send.clone();
        level.connect_value_notify(move |r| {
            let v = r.value() as u8;
            send(&|a| a.low_battery_percent = Some(v));
        });
    }
    {
        let send = send.clone();
        charged_row.connect_active_notify(move |r| {
            let on = r.is_active();
            send(&|a| a.notify_charged = Some(on));
        });
    }
    battery.add(&low_row);
    battery.add(&level);
    battery.add(&charged_row);
    battery.set_sensitive(known);
    notes.add(&battery);
    dialog.add(&notes);

    // About
    let about = page("About", "help-about-symbolic");
    let info = group(
        "Sintonia",
        Some(
            "A Linux app for the SteelSeries Arctis Nova 7, in the spirit of SteelSeries Sonar. Not affiliated with SteelSeries.",
        ),
    );
    let gui_version = env!("CARGO_PKG_VERSION");
    info.add(&info_row("Version", gui_version));
    if !st.version.is_empty() && st.version != gui_version {
        info.add(&info_row(
            "Service version",
            &format!("{} (restart the service to update)", st.version),
        ));
    }
    info.add(&info_row(
        "Headset",
        st.device.as_deref().unwrap_or("Not connected"),
    ));
    info.add(&info_row("Licence", "GNU AGPL 3.0 or later"));
    about.add(&info);
    let links = group("Links", None);
    links.add(&link_row(
        "Documentation",
        "Guides in English and Portuguese",
        DOCS_URL,
    ));
    links.add(&link_row("Source code", "GitHub", REPO_URL));
    links.add(&link_row(
        "Report a problem",
        "Open an issue on GitHub",
        "https://github.com/EttoreCSenatore/sintonia/issues",
    ));
    about.add(&links);
    let credits = group("Credits", None);
    credits.add(&info_row(
        "Nova 7 correction EQ",
        "AutoEq by Jaakko Pasanen (MIT), from a Rtings measurement",
    ));
    credits.add(&info_row(
        "Virtual surround",
        "MIT KEMAR HRTF, shipped with libmysofa",
    ));
    credits.add(&info_row(
        "Noise reduction",
        "WebRTC audio processing, through PipeWire",
    ));
    about.add(&credits);
    dialog.add(&about);

    if let Some(name) = page_name {
        dialog.set_visible_page_name(name);
    }
    dialog.present(Some(parent));
}
