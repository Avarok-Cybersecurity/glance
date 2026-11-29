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
/// prohibited (`a` only without `href`), sorted.
const NAMING_PROHIBITED_ELEMENTS: &[&str] = &[
    "abbr",
    "b",
    "bdi",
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
    if tag.eq_ignore_ascii_case("a") {
        return !has_href;
    }
    NAMING_PROHIBITED_ELEMENTS
        .iter()
        .any(|t| t.eq_ignore_ascii_case(tag))
}
