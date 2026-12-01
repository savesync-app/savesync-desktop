//! The app's language: the one picked in Settings, else the system's. The texts and their
//! translations are in `savesync-core` (`locales/*.json`), the same as in the web console.

use savesync_core::i18n::{self, Lang};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static SYSTEM: OnceLock<Lang> = OnceLock::new();

pub fn current() -> Lang {
    Lang::ALL[CURRENT.load(Ordering::Relaxed).min(Lang::ALL.len() - 1)]
}

pub fn set(lang: Lang) {
    CURRENT.store(Lang::ALL.iter().position(|l| *l == lang).unwrap_or(0), Ordering::Relaxed);
}

/// Previews: the language "Automatic" stands for, instead of the system's.
pub fn pin_system(lang: Lang) {
    let _ = SYSTEM.set(lang);
}

/// The system's language: Windows and macOS settings, `LANG` and friends on Linux.
pub fn system() -> Lang {
    if let Some(lang) = SYSTEM.get() {
        return *lang;
    }
    let locales: Vec<String> = sys_locale::get_locales().collect();
    if locales.is_empty() {
        return Lang::from_env();
    }
    Lang::guess(locales.iter().map(String::as_str))
}

/// The language for a setting (`None` or an unknown code: the system's).
pub fn resolve(setting: Option<&str>) -> Lang {
    setting.and_then(Lang::from_code).unwrap_or_else(system)
}

pub fn t(key: &str) -> String {
    i18n::t(current(), key)
}

pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    i18n::tf(current(), key, args)
}

/// A text with a number: `tn(3, "{n} game", "{n} games")`.
pub fn tn(n: u64, one: &str, other: &str) -> String {
    i18n::tn(current(), n, one, other, &[])
}

/// A text the server or the sync engine wrote in English (activity, labels, messages).
pub fn msg(text: &str) -> String {
    i18n::message(current(), text)
}

#[cfg(test)]
mod tests {
    use savesync_core::i18n::{has, Lang};

    /// Every text the app shows has a translation in every language.
    #[test]
    fn every_text_is_translated() {
        let mut missing = Vec::new();
        for file in walk(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))) {
            let src = std::fs::read_to_string(&file).unwrap();
            for key in keys(&src) {
                for lang in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
                    if !has(lang, &key) && key.chars().any(char::is_alphabetic) {
                        missing.push(format!("{} {}: {key:?}", lang.code(), file.file_name().unwrap().to_string_lossy()));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "not translated:\n{}", missing.join("\n"));
    }

    fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("i18n.rs") {
                out.push(p);
            }
        }
        out
    }

    /// The first string of every `t("…")`, `tf("…"` and `tn(n, "…"` call.
    pub fn keys(src: &str) -> Vec<String> {
        let mut out = Vec::new();
        for call in ["t(\"", "tf(\"", "i18n::t(\"", "i18n::tf(\""] {
            let mut rest = src;
            while let Some(i) = rest.find(call) {
                let before = rest[..i].chars().last();
                rest = &rest[i + call.len()..];
                if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                if let Some(s) = literal(rest) {
                    out.push(s);
                }
            }
        }
        let mut rest = src;
        while let Some(i) = rest.find("tn(") {
            let before = rest[..i].chars().last();
            rest = &rest[i + 3..];
            if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            if let Some(q) = rest.find('"').filter(|q| !rest[..*q].contains(')')) {
                if let Some(s) = literal(&rest[q + 1..]) {
                    out.push(s);
                }
            }
        }
        out
    }

    /// A Rust string literal's content up to its closing quote.
    fn literal(s: &str) -> Option<String> {
        let mut out = String::new();
        let mut chars = s.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => return Some(out),
                '\\' => match chars.next()? {
                    'n' => out.push('\n'),
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '\'' => out.push('\''),
                    c => out.push(c),
                },
                c => out.push(c),
            }
        }
        None
    }
}
