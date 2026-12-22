//! Shared UI context: talking to the daemon without blocking the UI.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::{gio, glib};
use sintonia_ipc::look::{Language, Look};
use sintonia_ipc::{Request, Response, State, call};

pub struct Ctx {
    pub toasts: adw::ToastOverlay,
    /// True while the UI is being filled from daemon state: widget
    /// handlers must not send requests back.
    pub updating: Cell<bool>,
    pub refresh: RefCell<Option<Rc<dyn Fn()>>>,
    /// Requests on their way to the daemon.
    pub in_flight: Cell<u32>,
    /// Changes whenever a request starts or ends: a state read across such
    /// a change may be from before it, so it is not shown.
    pub epoch: Cell<u64>,
    /// Show the Equalizer page with the mic EQ selected.
    pub open_mic_eq: RefCell<Option<Rc<dyn Fn()>>>,
    /// The latest daemon state (the Settings dialog is built from it).
    pub last_state: RefCell<Option<State>>,
    /// Theme and language in use.
    pub look: Cell<Look>,
    /// Build the window's content again (after a language change).
    pub rebuild: RefCell<Option<Rc<dyn Fn()>>>,
    /// Told whether the service answers, after each poll (Settings dialog).
    pub on_service: RefCell<Option<ServiceFn>>,
    /// Did it answer the last time?
    pub service_up: Cell<bool>,
    /// Select an EQ target ("game", ..., "mic") in the EQ editor.
    pub select_eq: RefCell<Option<SelectFn>>,
}

pub type CtxRef = Rc<Ctx>;
pub type ServiceFn = Rc<dyn Fn(bool)>;
pub type SelectFn = Rc<dyn Fn(&str)>;

impl Ctx {
    pub fn new(toasts: adw::ToastOverlay) -> CtxRef {
        Rc::new(Self {
            toasts,
            updating: Cell::new(false),
            refresh: RefCell::new(None),
            in_flight: Cell::new(0),
            epoch: Cell::new(0),
            open_mic_eq: RefCell::new(None),
            select_eq: RefCell::new(None),
            last_state: RefCell::new(None),
            look: Cell::new(load_look()),
            rebuild: RefCell::new(None),
            on_service: RefCell::new(None),
            service_up: Cell::new(false),
        })
    }

    pub fn toast(&self, text: &str) {
        self.toasts.add_toast(adw::Toast::new(text));
    }

    /// Send a request (ignored while filling widgets), then refresh.
    pub fn send(self: &Rc<Self>, req: Request) {
        if self.updating.get() {
            return;
        }
        let ctx = self.clone();
        ctx.in_flight.set(ctx.in_flight.get() + 1);
        ctx.epoch.set(ctx.epoch.get() + 1);
        glib::spawn_future_local(async move {
            match gio::spawn_blocking(move || call(&req)).await {
                Ok(Ok(Response::Error { message })) => ctx.toast(&message),
                Ok(Err(e)) => ctx.toast(&format!("{e:#}")),
                _ => {}
            }
            ctx.in_flight.set(ctx.in_flight.get() - 1);
            ctx.epoch.set(ctx.epoch.get() + 1);
            let refresh = ctx.refresh.borrow().clone();
            if let Some(refresh) = refresh {
                refresh();
            }
        });
    }
}

/// The user's theme and language. Docs screenshots do not depend on them:
/// `SINTONIA_LANG` (en, pt-BR) picks the language there.
fn load_look() -> Look {
    if std::env::var_os("SINTONIA_FAKE_STATE").is_none() {
        return Look::load();
    }
    let language = match std::env::var("SINTONIA_LANG").as_deref() {
        Ok("pt-BR") => Language::PtBr,
        _ => Language::En,
    };
    Look {
        language,
        ..Default::default()
    }
}

/// Fetch state from the daemon on a worker thread. For docs screenshots,
/// `SINTONIA_FAKE_STATE=<file.json>` reads a made-up state instead, so no
/// real apps or devices end up in public images.
pub async fn fetch_state() -> Result<State, String> {
    if let Some(path) = std::env::var_os("SINTONIA_FAKE_STATE") {
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        return serde_json::from_str(&text).map_err(|e| e.to_string());
    }
    match gio::spawn_blocking(|| call(&Request::GetState)).await {
        Ok(Ok(Response::State(s))) => Ok(s),
        Ok(Ok(Response::Error { message })) => Err(message),
        Ok(Ok(Response::Ok)) => Err("unexpected reply".into()),
        Ok(Err(e)) => Err(format!("{e:#}")),
        Err(_) => Err("worker thread failed".into()),
    }
}
