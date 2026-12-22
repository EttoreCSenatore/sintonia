//! Texts of the window and tray in the chosen language. The English text in
//! the code is the key; what has no translation stays in English.

mod pt_br;

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use sintonia_ipc::look::Language;

static PORTUGUESE: AtomicBool = AtomicBool::new(false);

pub fn set_language(language: Language) {
    PORTUGUESE.store(language.resolve() == Language::PtBr, Ordering::Relaxed);
}

/// `text` in the chosen language.
pub fn tr(text: &str) -> &str {
    static TABLE: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    if !PORTUGUESE.load(Ordering::Relaxed) {
        return text;
    }
    TABLE
        .get_or_init(|| pt_br::PT_BR.iter().copied().collect())
        .get(text)
        .copied()
        .unwrap_or(text)
}

/// Like [`tr`], with `{name}` replaced by each argument.
pub fn trf(text: &str, args: &[(&str, &dyn Display)]) -> String {
    // One pass, so braces inside a value (an app's name, say) stay as they are.
    let mut out = String::new();
    let mut rest = tr(text);
    while let Some((before, after)) = rest.split_once('{') {
        out += before;
        let (name, tail) = after.split_once('}').unwrap_or((after, ""));
        match args.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => out += &value.to_string(),
            None => out += &format!("{{{name}}}"),
        }
        rest = tail;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First string literal of each `tr(` / `trf(` call in the sources.
    fn texts_in_code() -> Vec<String> {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        for file in std::fs::read_dir(src).unwrap().flatten() {
            let path = file.path();
            if path.extension().is_none_or(|e| e != "rs") || path.ends_with("i18n.rs") {
                continue;
            }
            let code = std::fs::read_to_string(&path).unwrap();
            for call in ["tr(", "trf("] {
                for (i, _) in code.match_indices(call) {
                    let boundary = code[..i]
                        .chars()
                        .next_back()
                        .is_none_or(|c| !c.is_alphanumeric() && c != '_');
                    let arg = code[i + call.len()..].trim_start();
                    if boundary && let Some(t) = arg.strip_prefix('"') {
                        found.push(t[..t.find('"').unwrap()].to_owned());
                    }
                }
            }
        }
        found
    }

    fn placeholders(s: &str) -> Vec<&str> {
        let mut v: Vec<_> = s
            .split('{')
            .skip(1)
            .filter_map(|p| p.split_once('}').map(|x| x.0))
            .collect();
        v.sort();
        v
    }

    #[test]
    fn everything_is_translated_once() {
        let table: HashMap<_, _> = pt_br::PT_BR.iter().copied().collect();
        assert_eq!(table.len(), pt_br::PT_BR.len(), "repeated text");
        let texts = texts_in_code();
        assert!(texts.len() > 150, "found only {}", texts.len());
        let missing: Vec<_> = texts
            .iter()
            .filter(|t| !table.contains_key(t.as_str()))
            .collect();
        assert!(missing.is_empty(), "no translation for {missing:?}");
        for (en, pt) in pt_br::PT_BR {
            assert_eq!(placeholders(en), placeholders(pt), "{en}");
        }
    }

    #[test]
    fn switches_and_fills_in() {
        set_language(Language::PtBr);
        assert_eq!(tr("Settings"), "Configurações");
        assert_eq!(tr("some app"), "some app");
        let app = "a{channel}b";
        assert_eq!(
            trf(
                "“{app}” will always play on {channel}",
                &[("app", &app), ("channel", &"Chat")]
            ),
            "“a{channel}b” vai sempre tocar no Chat"
        );
        set_language(Language::En);
        assert_eq!(tr("Settings"), "Settings");
    }
}
