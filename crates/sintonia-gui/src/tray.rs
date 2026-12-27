//! StatusNotifierItem tray icon (KDE Plasma, and GNOME with the AppIndicator extension).

use crate::i18n::tr;
use ksni::menu::{MenuItem, StandardItem};

pub enum TrayCmd {
    Toggle,
    Show,
    Settings,
    Quit,
}

pub struct Tray {
    pub tx: async_channel::Sender<TrayCmd>,
    pub summary: String,
    pub low_battery: bool,
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "sintonia".into()
    }

    fn title(&self) -> String {
        "Sintonia".into()
    }

    fn icon_name(&self) -> String {
        if self.low_battery {
            "battery-caution".into()
        } else {
            "audio-headset".into()
        }
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "Sintonia".into(),
            description: self.summary.clone(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32, _token: Option<String>) {
        let _ = self.tx.send_blocking(TrayCmd::Toggle);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: self.summary.clone(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: tr("Open Sintonia").into(),
                icon_name: "audio-headset".into(),
                activate: Box::new(|t: &mut Self, _token| {
                    let _ = t.tx.send_blocking(TrayCmd::Show);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: tr("Settings…").into(),
                icon_name: "preferences-system".into(),
                activate: Box::new(|t: &mut Self, _token| {
                    let _ = t.tx.send_blocking(TrayCmd::Settings);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: tr("Quit").into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|t: &mut Self, _token| {
                    let _ = t.tx.send_blocking(TrayCmd::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}
