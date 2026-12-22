//! sintonia-gui: desktop window and tray icon for the Sintonia daemon.
//!
//! `sintonia-gui --hidden` starts in the tray only (used for autostart).
//! Closing the window keeps the tray running; quit from the tray menu.

mod channel_eq;
mod ctx;
mod mic;
mod pages;
mod settings;
mod stream;
mod tray;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use adw::prelude::*;
use gtk::glib;
use ksni::blocking::TrayMethods;
use sintonia_ipc::State;

use ctx::{Ctx, fetch_state};
use tray::{Tray, TrayCmd};

const APP_ID: &str = "io.github.EttoreCSenatore.Sintonia";

/// On hybrid laptops (an NVIDIA card plus an Intel/AMD one), keep GTK off the
/// NVIDIA card. GTK's default Vulkan renderer and NVIDIA's EGL would open
/// `/dev/nvidia*` and keep the dGPU from runtime-suspending for as long as the
/// tray icon lives. Render with GL through Mesa on the other GPU instead.
/// Anything the user already set (or `prime-run`) wins.
fn prefer_integrated_gpu() {
    const MESA_EGL: &str = "/usr/share/glvnd/egl_vendor.d/50_mesa.json";
    let env_set = |k: &str| std::env::var_os(k).is_some();
    if env_set("__NV_PRIME_RENDER_OFFLOAD")
        || env_set("DRI_PRIME")
        || env_set("GSK_RENDERER")
        || env_set("__EGL_VENDOR_LIBRARY_FILENAMES")
        || env_set("__EGL_VENDOR_LIBRARY_DIRS")
        || !std::path::Path::new(MESA_EGL).exists()
    {
        return;
    }
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return;
    };
    let (mut nvidia, mut other) = (false, false);
    for e in entries.flatten() {
        if !e.file_name().to_string_lossy().starts_with("renderD") {
            continue;
        }
        let Ok(driver) = std::fs::read_link(e.path().join("device/driver")) else {
            continue;
        };
        match driver.file_name().and_then(|n| n.to_str()) {
            Some("nvidia") => nvidia = true,
            Some(_) => other = true,
            None => {}
        }
    }
    if !(nvidia && other) {
        return;
    }
    // SAFETY: called first thing in main, before GTK or any other thread starts.
    unsafe {
        std::env::set_var("__EGL_VENDOR_LIBRARY_FILENAMES", MESA_EGL);
        std::env::set_var("__GLX_VENDOR_LIBRARY_NAME", "mesa");
        std::env::set_var("GSK_RENDERER", "ngl");
    }
}

fn main() -> glib::ExitCode {
    prefer_integrated_gpu();
    gtk::gio::resources_register_include!("sintonia.gresource").expect("bundled resources");
    let hidden = std::env::args().any(|a| a == "--hidden");
    let mut builder = adw::Application::builder().application_id(APP_ID);
    if std::env::var_os("SINTONIA_SCREENSHOT").is_some() {
        // Never hand off to (and pop up) the user's running instance.
        builder = builder.flags(gtk::gio::ApplicationFlags::NON_UNIQUE);
    }
    let app = builder.build();
    let started = Rc::new(Cell::new(false));
    app.connect_activate(move |app| {
        // A second launch re-activates the running instance: show the window.
        if let Some(win) = app
            .active_window()
            .or_else(|| app.windows().into_iter().next())
        {
            win.present();
            return;
        }
        if started.replace(true) {
            return;
        }
        build(app, !hidden);
    });
    // GTK must not see our own flags.
    let argv0 = std::env::args().next().unwrap_or_default();
    app.run_with_args(&[argv0])
}

fn build(app: &adw::Application, show: bool) {
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::IconTheme::for_display(&display)
            .add_resource_path("/io/github/EttoreCSenatore/Sintonia/icons");
    }
    let toasts = adw::ToastOverlay::new();
    let ctx = Ctx::new(toasts.clone());

    let stack = adw::ViewStack::new();
    let (mixer, u1) = pages::mixer(&ctx);
    let (headset, u2) = pages::headset(&ctx);
    let (eq, u3) = pages::equalizer(&ctx);
    let (routing, u4) = pages::routing(&ctx);
    let (mic_page, u5) = mic::page(&ctx);
    stack.add_titled_with_icon(&mixer, Some("mixer"), "Mixer", "audio-volume-high-symbolic");
    stack.add_titled_with_icon(
        &headset,
        Some("headset"),
        "Headset",
        "audio-headset-symbolic",
    );
    stack.add_titled_with_icon(
        &mic_page,
        Some("mic"),
        "Mic",
        "audio-input-microphone-symbolic",
    );
    stack.add_titled_with_icon(&eq, Some("eq"), "Equalizer", "sintonia-equalizer-symbolic");
    stack.add_titled_with_icon(
        &routing,
        Some("routing"),
        "Routing",
        "sintonia-routing-symbolic",
    );
    let updaters: Rc<Vec<pages::Updater>> = Rc::new(vec![u1, u2, u5, u3, u4]);
    {
        let (stack, ctx2) = (stack.clone(), ctx.clone());
        *ctx.open_mic_eq.borrow_mut() = Some(Rc::new(move || {
            stack.set_visible_child_name("eq");
            if let Some(select) = ctx2.select_eq.borrow().clone() {
                select("mic");
            }
        }));
    }
    // Open on a given page: mixer, headset, mic, eq, routing (for screenshots).
    if let Ok(page) = std::env::var("SINTONIA_PAGE") {
        stack.set_visible_child_name(&page);
    }

    let switcher = adw::ViewSwitcher::new();
    switcher.set_stack(Some(&stack));
    switcher.set_policy(adw::ViewSwitcherPolicy::Wide);
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&switcher));
    let battery = gtk::Label::new(None);
    battery.add_css_class("dim-label");
    header.pack_start(&battery);
    let gear = gtk::Button::from_icon_name("emblem-system-symbolic");
    gear.set_tooltip_text(Some("Settings (Ctrl+,)"));
    header.pack_end(&gear);

    let banner = adw::Banner::new("");
    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.add_top_bar(&banner);
    toasts.set_child(Some(&stack));
    view.set_content(Some(&toasts));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Sintonia")
        .icon_name("audio-headset")
        .default_width(820)
        .default_height(780)
        .content(&view)
        .build();
    window.set_hide_on_close(true);

    // Keep running in the tray when the window is closed.
    let hold = Rc::new(RefCell::new(Some(app.hold())));

    // Settings: gear button, Ctrl+, and the tray menu.
    let open_settings = {
        let (ctx, window) = (ctx.clone(), window.clone());
        Rc::new(move || {
            window.present();
            settings::open(&ctx, &window, None);
        })
    };
    {
        let f = open_settings.clone();
        gear.connect_clicked(move |_| f());
        let action = gtk::gio::SimpleAction::new("settings", None);
        let f = open_settings.clone();
        action.connect_activate(move |_, _| f());
        window.add_action(&action);
        app.set_accels_for_action("win.settings", &["<Control>comma"]);
    }
    // Without "keep running in the tray", closing the window quits.
    {
        let (app, hold) = (app.clone(), hold.clone());
        window.connect_close_request(move |w| {
            if !w.hides_on_close() {
                hold.borrow_mut().take();
                app.quit();
            }
            glib::Propagation::Proceed
        });
    }

    // Tray icon on its own thread; commands come back through a channel.
    let (tx, rx) = async_channel::unbounded::<TrayCmd>();
    let screenshot = std::env::var("SINTONIA_SCREENSHOT").ok();
    let tray_result = if screenshot.is_some() {
        Err(ksni::Error::WontShow)
    } else {
        (Tray {
            tx,
            summary: "Starting…".into(),
            low_battery: false,
        })
        .spawn()
    };
    let tray = match tray_result {
        Ok(handle) => Some(handle),
        Err(e) => {
            eprintln!("sintonia-gui: no tray icon ({e}); closing the window quits");
            hold.borrow_mut().take();
            window.set_hide_on_close(false);
            None
        }
    };
    {
        let (window, app, hold, open_settings) = (
            window.clone(),
            app.clone(),
            hold.clone(),
            open_settings.clone(),
        );
        glib::spawn_future_local(async move {
            while let Ok(cmd) = rx.recv().await {
                match cmd {
                    TrayCmd::Toggle if window.is_visible() => window.set_visible(false),
                    TrayCmd::Toggle | TrayCmd::Show => window.present(),
                    TrayCmd::Settings => open_settings(),
                    TrayCmd::Quit => {
                        hold.borrow_mut().take();
                        app.quit();
                    }
                }
            }
        });
    }

    // Poll the daemon: often while the window is open, rarely in the tray.
    let busy = Rc::new(Cell::new(false));
    let has_tray = tray.is_some();
    let apply = {
        let (ctx, updaters, banner, battery, window) = (
            ctx.clone(),
            updaters.clone(),
            banner.clone(),
            battery.clone(),
            window.clone(),
        );
        move |result: Result<State, String>| {
            let summary = match &result {
                Ok(st) => {
                    match &st.audio_error {
                        Some(e) => {
                            banner.set_title(&format!("Audio channels are not running: {e}"));
                            banner.set_revealed(true);
                        }
                        None => banner.set_revealed(false),
                    }
                    ctx.updating.set(true);
                    for u in updaters.iter() {
                        u(st);
                    }
                    ctx.updating.set(false);
                    *ctx.last_state.borrow_mut() = Some(st.clone());
                    if has_tray {
                        window.set_hide_on_close(st.app.close_to_tray);
                    }
                    summarize(st)
                }
                Err(e) => {
                    banner.set_title(&format!("Can’t reach the Sintonia service. {e}"));
                    banner.set_revealed(true);
                    ("Service not running".to_owned(), false)
                }
            };
            battery.set_label(&summary.0);
            if let Some(tray) = &tray {
                tray.update(|t| {
                    t.summary = summary.0.clone();
                    t.low_battery = summary.1;
                });
            }
        }
    };
    let apply = Rc::new(apply);
    let refresh: Rc<dyn Fn()> = {
        let (ctx, busy, apply) = (ctx.clone(), busy.clone(), apply.clone());
        Rc::new(move || {
            if busy.replace(true) {
                return;
            }
            let (ctx, busy, apply) = (ctx.clone(), busy.clone(), apply.clone());
            glib::spawn_future_local(async move {
                loop {
                    let epoch = ctx.epoch.get();
                    let result = fetch_state().await;
                    if ctx.epoch.get() == epoch && ctx.in_flight.get() == 0 {
                        apply(result);
                        break;
                    }
                    // Something was changed meanwhile: this state may be from
                    // before it. A request still running refreshes when done.
                    if ctx.in_flight.get() > 0 {
                        break;
                    }
                }
                busy.set(false);
            });
        })
    };
    *ctx.refresh.borrow_mut() = Some(refresh.clone());
    refresh();
    let tick = Cell::new(0u32);
    {
        let window = window.clone();
        glib::timeout_add_local(Duration::from_millis(700), move || {
            let t = tick.get().wrapping_add(1);
            tick.set(t);
            if window.is_visible() || t.is_multiple_of(15) {
                refresh();
            }
            glib::ControlFlow::Continue
        });
    }

    if screenshot.is_some() {
        window.set_default_size(820, 1500);
    }
    if show || screenshot.is_some() {
        window.present();
    }
    if let Ok(page) = std::env::var("SINTONIA_SETTINGS") {
        // Screenshot aid: open Settings on a page once state has loaded.
        let (ctx, window) = (ctx.clone(), window.clone());
        glib::timeout_add_local_once(Duration::from_millis(1200), move || {
            settings::open(&ctx, &window, Some(&page));
        });
    }
    if let Some(path) = screenshot {
        // Docs/testing aid: render the window to a PNG once data has loaded, then quit.
        let (window, app) = (window.clone(), app.clone());
        glib::timeout_add_local_once(Duration::from_millis(2500), move || {
            if let Err(e) = save_png(&window, &path) {
                eprintln!("sintonia-gui: screenshot failed: {e}");
            }
            app.quit();
        });
    }
}

fn save_png(window: &adw::ApplicationWindow, path: &str) -> Result<(), String> {
    let paintable = gtk::WidgetPaintable::new(Some(window));
    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(&snapshot, window.width() as f64, window.height() as f64);
    let node = snapshot.to_node().ok_or("nothing to render")?;
    let renderer = window.renderer().ok_or("no renderer")?;
    renderer
        .render_texture(&node, None)
        .save_to_png(path)
        .map_err(|e| e.to_string())
}

/// One line for the header and the tray, plus whether the battery is low.
fn summarize(st: &State) -> (String, bool) {
    match (&st.device, st.status) {
        (None, _) => ("Dongle not found".into(), false),
        (Some(_), Some(s)) if s.connected => {
            let charge = if s.charging { " ⚡" } else { "" };
            (
                format!("🎧 {}%{charge}", s.battery),
                !s.charging && s.battery <= 15,
            )
        }
        (Some(_), Some(_)) => ("Headset off".into(), false),
        (Some(_), None) => ("Connecting…".into(), false),
    }
}
