//! Element-level ARIA restrictions: elements that take no ARIA attributes
//! (rules-aria-tables-elements.md §2), and elements whose naming is prohibited when they have no
//! role (rules-aria-attrs-prohibited-required.md).

/// Which ARIA attributes an element may carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementAriaPolicy {
    Any,
    /// `br`, `wbr`, `picture`: only `aria-hidden`.
    OnlyAriaHidden,
    /// `col`, `colgroup`: none.
    NoAria,
}

pub fn element_aria_policy(tag: &str) -> ElementAriaPolicy {
    let is = |t: &str| tag.eq_ignore_ascii_case(t);
    if is("br") || is("wbr") || is("picture") {
        ElementAriaPolicy::OnlyAriaHidden
    } else if is("col") || is("colgroup") {
        ElementAriaPolicy::NoAria
    } else {
        ElementAriaPolicy::Any
    }
}

/// `aria-allowed-attr-elm`: may this element carry this ARIA attribute? `aria-colindextext`
/// and `aria-rowindextext` are let through everywhere (observed).
pub fn element_allows_aria_attr(tag: &str, attr: &str) -> bool {
    if attr == "aria-colindextext" || attr == "aria-rowindextext" {
        return true;
    }
    match element_aria_policy(tag) {
        ElementAriaPolicy::Any => true,
        ElementAriaPolicy::OnlyAriaHidden => attr == "aria-hidden",
        ElementAriaPolicy::NoAria => false,
    }
}

/// Elements without a `role` attribute on which `aria-label`/`aria-labelledby` are
/// prohibited (`a` and `area` only without `href`), sorted.
const NAMING_PROHIBITED_ELEMENTS: &[&str] = &[
    "abbr",
    "b",
    "bdi",
    "bdo",
    "caption",
    "cite",
    "code",
    "data",
    "dd",
    "del",
    "div",
    "em",
    "figcaption",
    "i",
    "ins",
    "kbd",
    "label",
    "legend",
    "mark",
    "p",
    "pre",
    "q",
    "rt",
    "s",
    "samp",
    "small",
    "span",
    "strong",
    "sub",
    "sup",
    "time",
    "u",
    "var",
];

/// The `elementsAllowedAriaLabel` option default (spec-defined interface).
pub const DEFAULT_ELEMENTS_ALLOWED_ARIA_LABEL: &[&str] = &["applet"];

pub fn is_naming_prohibited_element(tag: &str, has_href: bool) -> bool {
    if tag.eq_ignore_ascii_case("a") || tag.eq_ignore_ascii_case("area") {
        return !has_href;
    }
    NAMING_PROHIBITED_ELEMENTS
        .iter()
        .any(|t| t.eq_ignore_ascii_case(tag))
}

/// Names the HTML standard reserves although they match the custom-element grammar.
const RESERVED_CUSTOM_NAMES: [&str; 8] = [
    "annotation-xml",
    "color-profile",
    "font-face",
    "font-face-format",
    "font-face-name",
    "font-face-src",
    "font-face-uri",
    "missing-glyph",
];

/// A valid custom element name (HTML § valid custom element name): a lower-case ASCII letter,
/// then PCENChars including at least one `-`, and not a reserved name. Defined or not.
pub fn is_custom_element_name(name: &str) -> bool {
    let pcen = |c: char| {
        matches!(c, '-' | '.' | '_' | '0'..='9' | 'a'..='z' | '\u{B7}')
            || matches!(c as u32, 0xC0..=0xD6 | 0xD8..=0xF6 | 0xF8..=0x37D | 0x37F..=0x1FFF)
            || matches!(c as u32, 0x200C..=0x200D | 0x203F..=0x2040 | 0x2070..=0x218F)
            || matches!(c as u32, 0x2C00..=0x2FEF | 0x3001..=0xD7FF | 0xF900..=0xFDCF)
            || matches!(c as u32, 0xFDF0..=0xFFFD | 0x10000..=0xEFFFF)
    };
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.contains('-')
        && name.chars().all(pcen)
        && !RESERVED_CUSTOM_NAMES.contains(&name)
}
