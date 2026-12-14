mod language;

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};
use gpui::SharedString;

pub use fluent_bundle::FluentArgs;
pub use language::Language;

/// A locale bundle that can be shared across threads.
type Bundle = FluentBundle<FluentResource>;

/// The English bundle, parsed the first time a lookup needs it.
static BUNDLE: OnceLock<Bundle> = OnceLock::new();
/// Keys already reported missing from English, so a key that renders every frame warns once.
static UNKNOWN: Mutex<BTreeSet<Box<str>>> = Mutex::new(BTreeSet::new());

pub trait Value<'a> {
    fn value(self) -> FluentValue<'a>;
}

macro_rules! values {
    ($($type:ty),* $(,)?) => {
        $(
            impl<'a> Value<'a> for $type {
                fn value(self) -> FluentValue<'a> {
                    FluentValue::from(self)
                }
            }
        )*
    };
}

values![
    i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, String
];

impl<'a> Value<'a> for &'a str {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self)
    }
}

impl<'a> Value<'a> for &'a String {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self.as_str())
    }
}

impl<'a> Value<'a> for &'a SharedString {
    fn value(self) -> FluentValue<'a> {
        FluentValue::from(self.as_ref())
    }
}

#[macro_export]
macro_rules! t {
    ($key:literal) => {
        $crate::lookup($key, ::std::option::Option::None)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::FluentArgs::new();
        $(
            args.set(stringify!($name), $crate::Value::value($value));
        )+
        $crate::lookup($key, ::std::option::Option::Some(&args))
    }};
}

pub fn language() -> Language {
    Language::English
}

pub fn lookup(key: &str, args: Option<&FluentArgs>) -> SharedString {
    if let Some(text) = format(key, args) {
        return text;
    }
    warn_unknown(key);
    SharedString::from(key.to_owned())
}

pub fn translate(key: &str) -> SharedString {
    if let Some(text) = format(key, None) {
        return text;
    }
    SharedString::from(key.to_owned())
}

/// Logs a key that English lacks the first time it is drawn and stays quiet after.
fn warn_unknown(key: &str) {
    let Ok(mut unknown) = UNKNOWN.lock() else {
        return;
    };
    if unknown.contains(key) {
        return;
    }
    unknown.insert(key.into());
    log::warn!("i18n: {key} is missing from English");
}

fn format(key: &str, args: Option<&FluentArgs>) -> Option<SharedString> {
    let bundle = BUNDLE.get_or_init(bundle);
    let pattern = bundle.get_message(key)?.value()?;

    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, args, &mut errors);
    for error in &errors {
        log::warn!("i18n: cannot format {key}: {error}");
    }
    // The bundle is never dropped, so a message with nothing to fill in is shared as is.
    Some(match text {
        Cow::Borrowed(text) => SharedString::new_static(text),
        Cow::Owned(text) => SharedString::from(text),
    })
}

fn bundle() -> Bundle {
    let language = Language::English;
    let mut bundle = FluentBundle::new_concurrent(vec![language.tag()]);
    bundle.set_use_isolating(false);

    for (name, source) in language.sources() {
        match FluentResource::try_new((*source).to_owned()) {
            Ok(resource) => {
                if let Err(errors) = bundle.add_resource(resource) {
                    for error in errors {
                        log::error!("i18n: cannot load {}/{name}.ftl: {error}", language.id());
                    }
                }
            }
            Err((resource, errors)) => {
                for error in errors {
                    log::error!("i18n: cannot parse {}/{name}.ftl: {error}", language.id());
                }
                bundle.add_resource_overriding(resource);
            }
        }
    }
    bundle
}

#[cfg(test)]
fn ids(language: Language) -> impl Iterator<Item = &'static str> {
    language
        .sources()
        .iter()
        .flat_map(|&(_, source)| messages(source))
}

#[cfg(test)]
fn messages(source: &'static str) -> impl Iterator<Item = &'static str> {
    source.lines().filter_map(|line| {
        let end = line
            .find(|letter: char| {
                !(letter.is_ascii_alphanumeric() || letter == '-' || letter == '_')
            })
            .unwrap_or(line.len());
        let (id, rest) = line.split_at(end);
        let named = id.starts_with(|letter: char| letter.is_ascii_alphabetic());
        (named && rest.trim_start_matches(' ').starts_with('=')).then_some(id)
    })
}

#[cfg(test)]
fn keys(language: Language) -> Vec<&'static str> {
    let mut keys: Vec<&str> = ids(language).collect();
    keys.sort_unstable();
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_carries_every_key() {
        let english = keys(Language::English);
        assert!(english.len() > 100);
    }

    #[test]
    fn every_message_resolves() {
        for key in keys(Language::English) {
            assert!(format(key, None).is_some(), "{key} has no value");
        }
    }

    #[test]
    fn plurals_pick_the_right_category() {
        for (count, text) in [(1, "1 song"), (2, "2 songs"), (5, "5 songs")] {
            let mut args = FluentArgs::new();
            args.set("count", count);
            assert_eq!(format("count-songs", Some(&args)).unwrap(), text);
        }
    }

    #[test]
    fn translate_resolves_known_key_or_preserves_literal() {
        assert_eq!(translate("home-quick-picks"), "Quick picks");
        assert_eq!(translate("home-recently-added"), "Recently added");
        assert_eq!(translate("Top 50 - Global"), "Top 50 - Global");
    }
}
