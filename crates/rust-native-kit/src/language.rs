//! The words of the app in the language of the person.
//!
//! Put one file per language in a folder of the package, such as
//! `locales/en.toml` and `locales/ko.toml`:
//!
//! ```toml
//! hello = "Hello, {name}"
//!
//! [album]
//! title = "Album"
//! photos = { one = "{count} photo", other = "{count} photos" }
//! ```
//!
//! `translations!("locales")` makes a function of each entry. A wrong name or
//! a missing argument does not compile.
//!
//! ```ignore
//! mod words { rust_native::translations!("locales"); }
//! use words::words;
//!
//! #[screen]
//! fn home() -> impl View {
//!     let t = words();
//!     col! {
//!         text(move || t.hello("Ada")),
//!         text(move || t.album_photos(3)),
//!     }
//! }
//! ```
use crate::{Environment, Model, State, device::storage, environment, model, state};
use std::cell::RefCell;

const KEY: &str = "rnkit.language";
thread_local!(static CHOSEN: RefCell<Option<String>> = const { RefCell::new(None) });

/// The language of a window. It follows the system until the person chooses
/// one in the app.
#[derive(Clone, Copy)]
pub struct Language {
    system: Environment,
    chosen: State<Option<String>>,
}
impl Model for Language {
    fn create() -> Self {
        let chosen = state(|| CHOSEN.with_borrow(Clone::clone));
        storage::load(KEY, move |saved| {
            if saved.is_some() && CHOSEN.with_borrow(Option::is_none) {
                CHOSEN.set(saved.clone());
                chosen.set(saved);
            }
        });
        Self {
            system: environment(),
            chosen,
        }
    }
}

/// Call from a screen or component, like `environment()`.
pub fn language() -> Language {
    model::<Language>()
}

impl Language {
    /// The tag in use, such as `ko` or `pt-BR`.
    pub fn tag(self) -> String {
        self.chosen
            .get()
            .unwrap_or_else(|| self.system.locale().tag().to_owned())
    }
    /// What the person chose in the app.
    pub fn chosen(self) -> Option<String> {
        self.chosen.get()
    }
    /// Use one language and remember it, or follow the system with `None`.
    /// Other open windows take it over when the app starts again.
    pub fn choose(self, tag: Option<&str>) {
        let tag = tag.map(str::to_owned);
        match &tag {
            Some(tag) => storage::save(KEY, tag.clone()),
            None => storage::remove(KEY),
        }
        CHOSEN.set(tag.clone());
        self.chosen.set(tag);
    }
    #[doc(hidden)]
    pub fn pick(self, languages: &[&str]) -> usize {
        pick(&self.tag(), languages)
    }
}

/// The exact tag, then the longest one that contains it, then any region of
/// the same language. The first of the list stands in for all others.
fn pick(tag: &str, languages: &[&str]) -> usize {
    let same = |name: &str| {
        languages
            .iter()
            .position(|language| language.eq_ignore_ascii_case(name))
    };
    let mut part = tag;
    loop {
        if let Some(at) = same(part) {
            return at;
        }
        match part.rsplit_once('-') {
            Some((shorter, _)) => part = shorter,
            None => break,
        }
    }
    languages
        .iter()
        .position(|language| {
            language
                .split('-')
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case(part))
        })
        .unwrap_or(0)
}

/// The plural form that a language uses for a number.
#[doc(hidden)]
pub fn plural(language: &str, count: u64) -> &'static str {
    use intl_pluralrules::{PluralCategory as C, PluralRuleType, PluralRules};
    let known = PluralRules::get_locales(PluralRuleType::CARDINAL);
    let rules = [language, language.split('-').next().unwrap_or("en"), "en"]
        .into_iter()
        .find_map(|name| known.iter().find(|known| known.to_string() == name))
        .and_then(|name| PluralRules::create(name.clone(), PluralRuleType::CARDINAL).ok());
    match rules.and_then(|rules| rules.select(count).ok()) {
        Some(C::ZERO) => "zero",
        Some(C::ONE) => "one",
        Some(C::TWO) => "two",
        Some(C::FEW) => "few",
        Some(C::MANY) => "many",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::{pick, plural};

    #[test]
    fn the_closest_language_is_chosen() {
        let all = ["en", "ko", "pt-PT", "zh-Hant", "zh"];
        assert_eq!(pick("ko-KR", &all), 1);
        assert_eq!(pick("pt-BR", &all), 2);
        assert_eq!(pick("zh-Hant-TW", &all), 3);
        assert_eq!(pick("zh-Hans-CN", &all), 4);
        assert_eq!(pick("fr-FR", &all), 0);
    }
    #[test]
    fn plural_forms_follow_the_language() {
        assert_eq!(plural("en", 1), "one");
        assert_eq!(plural("ko", 1), "other");
        assert_eq!(plural("ru-RU", 3), "few");
    }
}
