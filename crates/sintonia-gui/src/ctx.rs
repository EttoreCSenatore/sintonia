//! Shared UI context: talking to the daemon without blocking the UI.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::{gio, glib};
use sintonia_ipc::{Request, Response, State, call};

pub struct Ctx {
    pub toasts: adw::ToastOverlay,
    /// True while the UI is being filled from daemon state: widget
    /// handlers must not send requests back.
    pub updating: Cell<bool>,
    pub refresh: RefCell<Option<Rc<dyn Fn()>>>,
    /// Show the Equalizer page with the mic EQ selected.
    pub open_mic_eq: RefCell<Option<Rc<dyn Fn()>>>,
    /// Select an EQ target ("game", ..., "mic") in the EQ editor.
    pub select_eq: RefCell<Option<SelectFn>>,
}

pub type CtxRef = Rc<Ctx>;
pub type SelectFn = Rc<dyn Fn(&str)>;

impl Ctx {
    pub fn new(toasts: adw::ToastOverlay) -> CtxRef {
        Rc::new(Self {
            toasts,
            updating: Cell::new(false),
            refresh: RefCell::new(None),
            open_mic_eq: RefCell::new(None),
            select_eq: RefCell::new(None),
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
        glib::spawn_future_local(async move {
            match gio::spawn_blocking(move || call(&req)).await {
                Ok(Ok(Response::Error { message })) => ctx.toast(&message),
                Ok(Err(e)) => ctx.toast(&format!("{e:#}")),
                _ => {}
            }
            let refresh = ctx.refresh.borrow().clone();
            if let Some(refresh) = refresh {
                refresh();
            }
        });
    }
}

/// Fetch state from the daemon on a worker thread.
pub async fn fetch_state() -> Result<State, String> {
    match gio::spawn_blocking(|| call(&Request::GetState)).await {
        Ok(Ok(Response::State(s))) => Ok(s),
        Ok(Ok(Response::Error { message })) => Err(message),
        Ok(Ok(Response::Ok)) => Err("unexpected reply".into()),
        Ok(Err(e)) => Err(format!("{e:#}")),
        Err(_) => Err("worker thread failed".into()),
    }
}
