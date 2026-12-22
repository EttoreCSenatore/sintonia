//! Settings dialog. Its shape follows OMEN Space: appearance and language
//! first, the background service's state at hand, sections in tabs
//! (General, Audio, Notifications, About). Open it from the gear in the
//! header bar, Ctrl+, or the tray menu.

use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;
use sintonia_ipc::app::LOW_BATTERY_RANGE;
use sintonia_ipc::look::{Language, Look, Theme};
use sintonia_ipc::{AppPatch, Request, autostart};

use crate::ctx::CtxRef;
use crate::i18n::{self, tr, trf};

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

fn page(name: &str, title: &str, icon: &str) -> adw::PreferencesPage {
    let p = adw::PreferencesPage::new();
    p.set_title(title);
    p.set_name(Some(name));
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

pub fn apply_theme(theme: Theme) {
    adw::StyleManager::default().set_color_scheme(match theme {
        Theme::Auto => adw::ColorScheme::Default,
        Theme::Light => adw::ColorScheme::ForceLight,
        Theme::Dark => adw::ColorScheme::ForceDark,
    });
}

fn save_look(ctx: &CtxRef, look: Look) {
    ctx.look.set(look);
    if let Err(e) = look.save() {
        ctx.toast(&format!("{e:#}"));
    }
}

/// Theme and language.
fn appearance(
    ctx: &CtxRef,
    window: &adw::ApplicationWindow,
    dialog: &adw::PreferencesDialog,
) -> adw::PreferencesGroup {
    let g = group(tr("Appearance and language"), None);
    let theme = adw::ActionRow::new();
    theme.set_title(tr("Theme"));
    theme.set_subtitle(tr("Auto follows your desktop"));
    let pill = adw::ToggleGroup::new();
    for label in [tr("Auto"), tr("Light"), tr("Dark")] {
        pill.add(adw::Toggle::builder().label(label).build());
    }
    let index = Theme::ALL.iter().position(|t| *t == ctx.look.get().theme);
    pill.set_active(index.unwrap_or(0) as u32);
    pill.set_valign(gtk::Align::Center);
    {
        let ctx = ctx.clone();
        pill.connect_active_notify(move |p| {
            if let Some(theme) = Theme::ALL.get(p.active() as usize) {
                apply_theme(*theme);
                save_look(
                    &ctx,
                    Look {
                        theme: *theme,
                        ..ctx.look.get()
                    },
                );
            }
        });
    }
    theme.add_suffix(&pill);
    g.add(&theme);

    let language = adw::ComboRow::new();
    language.set_title(tr("Language"));
    language.set_subtitle(tr("Changes right away"));
    language.set_model(Some(&gtk::StringList::new(&[
        tr("System"),
        "English",
        "Português (Brasil)",
    ])));
    let index = Language::ALL
        .iter()
        .position(|l| *l == ctx.look.get().language);
    language.set_selected(index.unwrap_or(0) as u32);
    {
        let (ctx, window, dialog) = (ctx.clone(), window.clone(), dialog.downgrade());
        language.connect_selected_notify(move |r| {
            let Some(language) = Language::ALL.get(r.selected() as usize).copied() else {
                return;
            };
            save_look(
                &ctx,
                Look {
                    language,
                    ..ctx.look.get()
                },
            );
            i18n::set_language(language);
            // Not from inside the row's own handler: it goes away too.
            let (ctx, window, dialog) = (ctx.clone(), window.clone(), dialog.clone());
            glib::idle_add_local_once(move || {
                if let Some(rebuild) = ctx.rebuild.borrow().clone() {
                    rebuild();
                }
                reopen(&ctx, &window, &dialog);
            });
        });
    }
    g.add(&language);
    g
}

/// Close the dialog and open it again on General, with new texts or values.
fn reopen(
    ctx: &CtxRef,
    window: &adw::ApplicationWindow,
    dialog: &glib::WeakRef<adw::PreferencesDialog>,
) {
    let Some(dialog) = dialog.upgrade() else {
        return;
    };
    let page = dialog.visible_page_name();
    dialog.force_close();
    open(ctx, window, page.as_deref());
}

/// Whether the background service answers, with a way to start it. Returns
/// the group and a closure that shows the state.
fn service(ctx: &CtxRef) -> (adw::PreferencesGroup, impl Fn(bool) + use<>) {
    let g = group(tr("Service"), None);
    let row = adw::ActionRow::new();
    row.set_title(tr("Service status"));
    row.set_subtitle(tr(
        "The background service that runs the channels and talks to the headset",
    ));
    let start = gtk::Button::with_label(tr("Start"));
    start.set_valign(gtk::Align::Center);
    let status = gtk::Label::new(None);
    row.add_suffix(&status);
    row.add_suffix(&start);
    g.add(&row);
    {
        let ctx = ctx.clone();
        start.connect_clicked(move |b| {
            b.set_sensitive(false);
            let (ctx, b) = (ctx.clone(), b.clone());
            glib::spawn_future_local(async move {
                let result = gtk::gio::spawn_blocking(autostart::start_service).await;
                if let Ok(Err(e)) = result {
                    ctx.toast(&trf(
                        "Can’t start the service: {error}",
                        &[("error", &format!("{e:#}"))],
                    ));
                }
                b.set_sensitive(true);
                if let Some(refresh) = ctx.refresh.borrow().clone() {
                    refresh();
                }
            });
        });
    }
    let show = move |up: bool| {
        status.set_label(if up { tr("Running") } else { tr("Stopped") });
        status.set_css_classes(&[if up { "success" } else { "error" }]);
        start.set_visible(!up);
    };
    (g, show)
}

/// Open the Settings dialog over `window`, on `page` (general, audio,
/// notifications, about) if given.
pub fn open(
    ctx: &CtxRef,
    window: &adw::ApplicationWindow,
    page_name: Option<&str>,
) -> adw::PreferencesDialog {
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
    dialog.set_title(tr("Settings"));

    // General
    let general = page("general", tr("General"), "preferences-system-symbolic");
    general.add(&appearance(ctx, window, &dialog));
    let startup = group(tr("Startup"), None);
    let autostart_row = switch(
        tr("Start with the system"),
        tr("Run the service and the tray icon when you log in"),
        autostart::is_enabled(),
    );
    let hidden_row = switch(
        tr("Start minimized"),
        tr("Only the tray icon appears at login, not the window"),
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
    general.add(&startup);
    let window_group = group(tr("Window"), None);
    let tray_row = switch(
        tr("Keep running in the tray"),
        tr("Closing the window leaves Sintonia in the tray; quit from the tray menu"),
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
    let (service_group, show_service) = service(ctx);
    general.add(&window_group);
    general.add(&service_group);
    dialog.add(&general);

    // Audio
    let audio = page("audio", tr("Audio"), "audio-speakers-symbolic");
    let defaults = group(
        tr("Default devices"),
        Some(tr(
            "While Sintonia runs. When it stops, your previous defaults come back.",
        )),
    );
    let out_row = switch(
        tr("Sintonia Game as default output"),
        tr("Apps that use the default output play on Game"),
        st.app.make_default_output,
    );
    let in_row = switch(
        tr("Sintonia Mic as default input"),
        tr("Apps that use the default input get the processed mic"),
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
    audio.add(&defaults);
    dialog.add(&audio);

    // Notifications
    let notes = page(
        "notifications",
        tr("Notifications"),
        "sintonia-bell-symbolic",
    );
    let battery = group(tr("Headset battery"), None);
    let low_row = switch(
        tr("Low battery"),
        tr("Warn when the battery drops to the level below, and again at 5 %"),
        st.app.notify_low_battery,
    );
    let level =
        adw::SpinRow::with_range(LOW_BATTERY_RANGE.0 as f64, LOW_BATTERY_RANGE.1 as f64, 5.0);
    level.set_title(tr("Warn at"));
    level.set_subtitle(tr("Percent"));
    level.set_value(st.app.low_battery_percent as f64);
    level.set_sensitive(st.app.notify_low_battery);
    let charged_row = switch(
        tr("Fully charged"),
        tr("Tell me when charging reaches 100 %"),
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
    notes.add(&battery);
    dialog.add(&notes);

    // About
    let about = page("about", tr("About"), "help-about-symbolic");
    let info = group(
        "Sintonia",
        Some(tr(
            "A Linux app for the SteelSeries Arctis Nova 7, in the spirit of SteelSeries Sonar. Not affiliated with SteelSeries.",
        )),
    );
    let gui_version = env!("CARGO_PKG_VERSION");
    info.add(&info_row(tr("Version"), gui_version));
    if !st.version.is_empty() && st.version != gui_version {
        info.add(&info_row(
            tr("Service version"),
            &trf(
                "{version} (restart the service to update)",
                &[("version", &st.version)],
            ),
        ));
    }
    info.add(&info_row(
        tr("Headset"),
        st.device.as_deref().unwrap_or(tr("Not connected")),
    ));
    info.add(&info_row(tr("Licence"), tr("GNU AGPL 3.0 or later")));
    about.add(&info);
    let links = group(tr("Links"), None);
    links.add(&link_row(
        tr("Documentation"),
        tr("Guides in English and Portuguese"),
        DOCS_URL,
    ));
    links.add(&link_row(tr("Source code"), "GitHub", REPO_URL));
    links.add(&link_row(
        tr("Report a problem"),
        tr("Open an issue on GitHub"),
        "https://github.com/EttoreCSenatore/sintonia/issues",
    ));
    about.add(&links);
    let credits = group(tr("Credits"), None);
    credits.add(&info_row(
        tr("Nova 7 correction EQ"),
        tr("AutoEq by Jaakko Pasanen (MIT), from a Rtings measurement"),
    ));
    credits.add(&info_row(
        tr("Virtual surround"),
        tr("MIT KEMAR HRTF, shipped with libmysofa"),
    ));
    credits.add(&info_row(
        tr("Noise reduction"),
        tr("WebRTC audio processing, through PipeWire"),
    ));
    about.add(&credits);
    dialog.add(&about);

    // Without the service these can't be changed.
    let needs_service: [gtk::Widget; 4] = [
        hidden_row.upcast(),
        window_group.upcast(),
        defaults.upcast(),
        battery.upcast(),
    ];
    let on_service = {
        let (ctx, window, dialog) = (ctx.clone(), window.clone(), dialog.downgrade());
        move |up: bool| {
            show_service(up);
            for w in &needs_service {
                w.set_sensitive(up);
            }
            if up && !known {
                // Opened before the service ever answered: show real values.
                ctx.on_service.borrow_mut().take();
                let (ctx, window, dialog) = (ctx.clone(), window.clone(), dialog.clone());
                glib::idle_add_local_once(move || reopen(&ctx, &window, &dialog));
            }
        }
    };
    on_service(ctx.service_up.get());
    let on_service: Rc<dyn Fn(bool)> = Rc::new(on_service);
    *ctx.on_service.borrow_mut() = Some(on_service.clone());
    {
        let ctx = ctx.clone();
        dialog.connect_closed(move |_| {
            // Unless a newer dialog is already listening.
            let mut slot = ctx.on_service.borrow_mut();
            if slot.as_ref().is_some_and(|f| Rc::ptr_eq(f, &on_service)) {
                slot.take();
            }
        });
    }
    if let Some(name) = page_name {
        dialog.set_visible_page_name(name);
    }
    dialog.present(Some(window));
    dialog
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find<T: IsA<gtk::Widget>>(root: &gtk::Widget, want: &dyn Fn(&T) -> bool) -> Option<T> {
        if let Some(w) = root.downcast_ref::<T>()
            && want(w)
        {
            return Some(w.clone());
        }
        let mut child = root.first_child();
        while let Some(c) = child {
            if let Some(found) = find(&c, want) {
                return Some(found);
            }
            child = c.next_sibling();
        }
        None
    }

    /// Writes window.json, so it only runs from the isolated test script.
    #[test]
    #[ignore = "run by scripts/teste-integracao.sh"]
    fn theme_language_and_service_status() {
        assert!(std::env::var_os("SINTONIA_ISOLATED").is_some());
        adw::init().expect("a display");
        let ctx = crate::ctx::Ctx::new(adw::ToastOverlay::new());
        ctx.last_state.replace(Some(Default::default()));
        let window = adw::ApplicationWindow::builder()
            .content(&ctx.toasts)
            .build();
        crate::content(&ctx, &window);
        let has_group = |title: &str| {
            let root = ctx.toasts.upcast_ref::<gtk::Widget>();
            find::<adw::PreferencesGroup>(root, &|g| g.title() == title).is_some()
        };
        assert!(has_group("Channels"));
        {
            let (ctx2, window) = (ctx.clone(), window.clone());
            ctx.rebuild.replace(Some(Rc::new(move || {
                crate::content(&ctx2, &window);
            })));
        }
        let dialog = open(&ctx, &window, None);
        let root = dialog.upcast_ref::<gtk::Widget>();
        let row = |title: &'static str| {
            find::<adw::PreferencesRow>(root, &|r| r.title() == title)
                .unwrap_or_else(|| panic!("no row {title}"))
        };
        let button = find::<gtk::Button>(root, &|b| b.label().as_deref() == Some("Start"));
        let button = button.expect("a Start button");
        // The service has not answered yet, then it does.
        assert!(button.get_visible() && !row("Start minimized").get_sensitive());
        let tell = ctx.on_service.borrow().clone().unwrap();
        tell(true);
        assert!(!button.get_visible() && row("Start minimized").get_sensitive());

        let pill = find::<adw::ToggleGroup>(root, &|_| true).expect("theme choice");
        pill.set_active(2);
        assert_eq!(Look::load().theme, Theme::Dark);
        assert!(adw::StyleManager::default().is_dark());

        let language = row("Language").downcast::<adw::ComboRow>().unwrap();
        language.set_selected(2);
        while glib::MainContext::default().iteration(false) {}
        assert_eq!(Look::load().language, Language::PtBr);
        assert_eq!(Look::load().theme, Theme::Dark, "the theme is kept");
        assert!(has_group("Canais") && !has_group("Channels"));
        i18n::set_language(Language::En);
    }
}
