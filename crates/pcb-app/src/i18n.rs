//! UI text, translated from `locales/<locale>.yml`.

use std::borrow::Cow;
use std::io;

use gpui::SharedString;
use pcb_core::{Error, InvalidPattern, Status};
use rust_i18n::t;

use crate::config;

const LANGUAGE_FILE: &str = "language.txt";
/// Chinese locales are named by region, but macOS reports the script, e.g. `zh-Hant-HK`.
const SCRIPT_LOCALES: [(&str, &str); 2] = [("zh-Hant", "zh-TW"), ("zh-Hans", "zh-CN")];

/// A locale with UI text.
pub struct Language {
    pub locale: String,
    /// The language's name in itself.
    pub name: SharedString,
    pub is_current: bool,
}

/// Applies the saved language, following the system until one is chosen.
pub fn init() {
    let text = config::read(LANGUAGE_FILE);
    apply(Some(text.trim()).filter(|locale| !locale.is_empty()));
}

pub fn set_language(locale: &str) -> io::Result<()> {
    apply(Some(locale));
    config::write(LANGUAGE_FILE, locale)
}

pub fn languages() -> impl Iterator<Item = Language> {
    let current = rust_i18n::locale();
    rust_i18n::available_locales!()
        .into_iter()
        .map(move |locale| Language {
            name: t!("language.name", locale = &locale).into_owned().into(),
            is_current: locale == *current,
            locale: locale.into_owned(),
        })
}

/// Uses the most specific match of `language`, then the system locale, otherwise the fallback `en`.
fn apply(language: Option<&str>) {
    let available = rust_i18n::available_locales!();
    let locale = language
        .map(str::to_owned)
        .into_iter()
        .chain(sys_locale::get_locale())
        .find_map(|locale| resolve(&locale, &available))
        .unwrap_or_else(|| "en".to_owned());
    rust_i18n::set_locale(&locale);
}

/// Matches `locale` against `available`, dropping subtags from the end: `zh-Hant-TW` → `zh-Hant` (as `zh-TW`) → `zh`.
fn resolve(locale: &str, available: &[Cow<'_, str>]) -> Option<String> {
    let mut locale = locale;
    loop {
        let target = SCRIPT_LOCALES
            .iter()
            .find(|(script, _)| script.eq_ignore_ascii_case(locale))
            .map_or(locale, |&(_, region)| region);
        if let Some(found) = available.iter().find(|a| a.eq_ignore_ascii_case(target)) {
            return Some(found.to_string());
        }
        locale = &locale[..locale.rfind('-')?];
    }
}

pub fn text(key: &str) -> SharedString {
    t!(key).into_owned().into()
}

pub fn quit(app: &str) -> SharedString {
    t!("menu.quit", app = app).into_owned().into()
}

pub fn status(status: &Status) -> SharedString {
    match status {
        Status::Unmatched => t!("status.unmatched"),
        Status::Matched => t!("status.matched"),
        Status::Unlocked => t!("status.unlocked"),
        Status::Bypassed => t!("status.bypassed"),
        Status::NoItem => t!("status.no_item"),
        Status::NotUpdated => t!("status.not_updated"),
        Status::Failed(err) => t!("status.failed", error = error(err)),
    }
    .into_owned()
    .into()
}

pub fn invalid_pattern(err: &InvalidPattern) -> SharedString {
    match err {
        InvalidPattern::Empty => t!("error.pattern_empty"),
        InvalidPattern::Regex(err) => t!("error.invalid_regex", error = err),
    }
    .into_owned()
    .into()
}

pub fn error(err: &Error) -> SharedString {
    match err {
        Error::Hook(err) => t!("error.hook", error = err),
        Error::Simulate(err) => t!("error.simulate", error = err),
        Error::Clipboard(err) => t!("error.clipboard", error = err),
    }
    .into_owned()
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn available() -> Vec<Cow<'static, str>> {
        vec!["en".into(), "zh-CN".into(), "zh-TW".into()]
    }

    #[test]
    fn exact_locale_is_used() {
        assert_eq!(resolve("zh-TW", &available()).as_deref(), Some("zh-TW"));
    }

    #[test]
    fn region_falls_back_to_language() {
        assert_eq!(resolve("en-US", &available()).as_deref(), Some("en"));
    }

    #[test]
    fn script_maps_to_region_locale() {
        assert_eq!(
            resolve("zh-Hant-HK", &available()).as_deref(),
            Some("zh-TW")
        );
        assert_eq!(
            resolve("zh-Hans-CN", &available()).as_deref(),
            Some("zh-CN")
        );
    }

    #[test]
    fn unsupported_locale_is_none() {
        assert_eq!(resolve("ja-JP", &available()), None);
    }

    #[test]
    fn every_locale_names_itself() {
        let names: Vec<_> = languages().map(|language| language.name).collect();
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), names.len(), "{names:?}");
    }

    #[test]
    fn english_text_is_bundled() {
        rust_i18n::set_locale("en");
        let status = status(&Status::Matched);
        assert!(!status.starts_with("en."), "{status}");
    }
}
