//! Which attributes a generated selector may use, and how each becomes a selector feature
//! (docs/design/10-selectors.md, "Features"). Inferred black-box from the reference's outputs.

use alloc::string::String;

use super::matcher::AttrOp;
use super::url;

/// Attributes never used as features: identity and styling (`id`, `class`, `style`) and state
/// that changes as people use the page.
const EXCLUDED: [&str; 18] = [
    "id",
    "class",
    "style",
    "tabindex",
    "disabled",
    "checked",
    "selected",
    "xmlns",
    "aria-activedescendant",
    "aria-busy",
    "aria-checked",
    "aria-disabled",
    "aria-expanded",
    "aria-grabbed",
    "aria-invalid",
    "aria-pressed",
    "aria-selected",
    "aria-valuenow",
];

/// Values longer than this (in UTF-16 code units) are never used as features.
const MAX_VALUE: usize = 30;

/// Most features one step combines.
pub const MAX_FEATURES: usize = 3;

pub fn utf16_len(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// The attribute name may become a feature: not excluded and not namespaced (`xlink:href`).
pub fn usable_name(name: &str) -> bool {
    !EXCLUDED.contains(&name) && !name.contains(':')
}

/// The attribute may become a feature of its element.
pub fn usable(name: &str, value: &str) -> bool {
    usable_name(name) && utf16_len(value) <= MAX_VALUE
}

/// The feature an attribute becomes: a URL suffix with `$=`, otherwise the whole value.
pub fn of(name: &str, value: &str) -> (AttrOp, String) {
    match url::URL_ATTRS
        .contains(&name)
        .then(|| url::suffix(value))
        .flatten()
    {
        Some(s) => (AttrOp::EndsWith, String::from(s)),
        None => (AttrOp::Equals, String::from(value)),
    }
}

/// Whether an element's attribute takes part in uniqueness checks at all: a value too long to
/// be a feature is invisible to them unless it is a URL with a suffix. Observed: a 35-character
/// `href` ending `#parsing` does not stop `a[href$="#parsing"]` being unique, while a long URL
/// ending `rss.xml` does stop `a[href$="rss.xml"]`.
pub fn visible(name: &str, value: &str) -> bool {
    utf16_len(value) <= MAX_VALUE
        || (url::URL_ATTRS.contains(&name) && url::suffix(value).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_values_and_visibility() {
        assert!(usable("data-x", "v"));
        assert!(!usable("aria-expanded", "true"));
        assert!(!usable("xlink:href", "#a"));
        assert!(usable("title", &"x".repeat(30)));
        assert!(!usable("title", &"x".repeat(31)));
        assert!(!usable("title", &"\u{1F600}".repeat(16)));
        assert_eq!(of("href", "/one"), (AttrOp::EndsWith, String::from("one")));
        assert_eq!(
            of("data-url", "/one"),
            (AttrOp::Equals, String::from("/one"))
        );
        assert!(visible(
            "href",
            &alloc::format!("/{}/rss.xml", "a".repeat(30))
        ));
        assert!(!visible(
            "href",
            &alloc::format!("{}#parsing", "x".repeat(27))
        ));
        assert!(!visible("title", &"x".repeat(31)));
    }
}
