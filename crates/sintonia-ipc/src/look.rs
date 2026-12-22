//! Theme and language of the window. Kept in a file of their own, written
//! by the window: they must work when the service is not running. The
//! service only reads the language, for its notifications.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Follow the desktop.
    #[default]
    Auto,
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Auto, Theme::Light, Theme::Dark];
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    /// Follow the system.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "pt-BR")]
    PtBr,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::Auto, Language::En, Language::PtBr];

    /// The language to show: never `Auto`.
    pub fn resolve(self) -> Language {
        match self {
            Language::Auto => from_locale(|k| std::env::var(k).ok()),
            other => other,
        }
    }
}

/// The locale variables, in the order the C library reads them.
fn from_locale(var: impl Fn(&str) -> Option<String>) -> Language {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(var)
        .find(|v| !v.is_empty())
        .unwrap_or_default();
    if locale.to_ascii_lowercase().starts_with("pt") {
        Language::PtBr
    } else {
        Language::En
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub language: Language,
}

fn path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("sintonia").join("window.json")
}

impl Look {
    /// Defaults if the file is missing or unreadable.
    pub fn load() -> Self {
        std::fs::read_to_string(path())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let p = path();
        std::fs::create_dir_all(p.parent().expect("has a parent"))?;
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(tmp, p)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_follows_the_locale() {
        let with = |vars: &'static [(&str, &str)]| {
            from_locale(|k| {
                vars.iter()
                    .find(|(n, _)| *n == k)
                    .map(|(_, v)| v.to_string())
            })
        };
        assert_eq!(with(&[("LANG", "pt_BR.UTF-8")]), Language::PtBr);
        assert_eq!(with(&[("LANG", "en_US.UTF-8")]), Language::En);
        assert_eq!(with(&[]), Language::En);
        // LC_ALL wins; an empty variable does not count.
        assert_eq!(
            with(&[("LC_ALL", "en_US.UTF-8"), ("LANG", "pt_BR.UTF-8")]),
            Language::En
        );
        assert_eq!(
            with(&[("LC_ALL", ""), ("LANG", "pt_BR.UTF-8")]),
            Language::PtBr
        );
    }

    #[test]
    fn file_format() {
        let l: Look = serde_json::from_str(r#"{"theme":"dark"}"#).unwrap();
        assert_eq!((l.theme, l.language), (Theme::Dark, Language::Auto));
        let l: Look = serde_json::from_str(r#"{"language":"pt-BR"}"#).unwrap();
        assert_eq!(l.language, Language::PtBr);
    }
}
