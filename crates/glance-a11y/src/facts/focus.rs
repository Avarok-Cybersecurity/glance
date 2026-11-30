//! Focusability and tab order (docs/spec/concepts-focus-lang.md), deviations included:
//! `iframe`, `audio`/`video` with `controls` and editing hosts without `tabindex` are not
//! focusable. `aria-disabled`, off-screen positioning and `opacity: 0` do not matter.

use super::at::is_inert;
use super::cache::memo;
use super::images::{image_using_map, map_of};
use super::visibility::is_hidden_for_everyone;
use crate::generated::snapshot_columns::NS_SVG;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The integer a `tabindex` value holds by the HTML rules for parsing integers (leading ASCII
/// whitespace, an optional sign, digits; trailing text ignored); `None` when it holds none.
pub fn parse_tabindex(value: &str) -> Option<i64> {
    let v = value.trim_start_matches(|c: char| c.is_ascii_whitespace());
    let (neg, digits) = match v.as_bytes().first() {
        Some(b'-') => (true, &v[1..]),
        Some(b'+') => (false, &v[1..]),
        _ => (false, v),
    };
    let end = digits
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(digits.len());
    let n: i64 = digits[..end].parse().ok()?;
    Some(if neg { -n } else { n })
}

/// The element's valid `tabindex`, if it has one.
pub fn tabindex(page: &Page<'_>, n: NodeId) -> Option<i64> {
    page.snapshot().attr(n, "tabindex").and_then(parse_tabindex)
}

/// Focusable by its own semantics, before `disabled`, `inert` and hiding are considered.
pub fn is_natively_focusable(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    if !snap.is_element(n) {
        return false;
    }
    if snap.namespace(n) == NS_SVG {
        return snap.tag(n) == "a"
            && (snap.attr(n, "href").is_some() || snap.attr(n, "xlink:href").is_some());
    }
    let has_href = snap.attr(n, "href").is_some();
    match () {
        _ if snap.is_html(n, "a") => has_href,
        _ if snap.is_html(n, "area") => {
            has_href && map_of(page, n).is_some_and(|m| image_using_map(page, m).is_some())
        }
        _ if snap.is_html(n, "input") => !input_type_is(page, n, "hidden"),
        _ if ["button", "select", "textarea"]
            .iter()
            .any(|t| snap.is_html(n, t)) =>
        {
            true
        }
        _ if snap.is_html(n, "summary") => is_first_summary(page, n),
        _ => false,
    }
}

/// The `type` attribute equals `ty`, ASCII case-insensitively and untrimmed: a padded value is
/// an unknown type, so a text field (HTML enumerated attribute).
pub fn input_type_is(page: &Page<'_>, n: NodeId, ty: &str) -> bool {
    page.snapshot()
        .attr(n, "type")
        .is_some_and(|t| t.eq_ignore_ascii_case(ty))
}

/// The first `summary` child of a `details` element.
pub fn is_first_summary(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.dom_parent(n)
        .filter(|&p| snap.is_html(p, "details"))
        .and_then(|p| snap.children(p).find(|&c| snap.is_html(c, "summary")))
        == Some(n)
}

const DISABLEABLE: [&str; 7] = [
    "button", "input", "select", "textarea", "optgroup", "option", "fieldset",
];

/// An element the `disabled` attribute applies to (a form control, `optgroup`, `option` or
/// `fieldset`).
pub fn can_be_disabled(page: &Page<'_>, n: NodeId) -> bool {
    DISABLEABLE.iter().any(|t| page.snapshot().is_html(n, t))
}

/// A form control that is disabled: its own `disabled` attribute, or a `disabled` fieldset
/// ancestor unless the control is inside that fieldset's first `legend`.
pub fn is_disabled(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    if !can_be_disabled(page, n) {
        return false;
    }
    if snap.attr(n, "disabled").is_some() {
        return true;
    }
    let mut child = n;
    let mut p = snap.dom_parent(n);
    while let Some(a) = p {
        if snap.is_html(a, "fieldset") && snap.attr(a, "disabled").is_some() {
            let legend = snap.children(a).find(|&c| snap.is_html(c, "legend"));
            if legend != Some(child) {
                return true;
            }
        }
        child = a;
        p = snap.dom_parent(a);
    }
    false
}

/// Focusable: not hidden for everyone, not inert, not disabled, and natively focusable or
/// given a valid `tabindex` (negative values included).
pub fn is_focusable(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    memo(&page.facts().focusable[n.idx()], || {
        let snap = page.snapshot();
        if !snap.is_element(n)
            || !(is_natively_focusable(page, n) || tabindex(page, n).is_some())
            || is_disabled(page, n)
            || is_inert(page, n)
        {
            return Ok(false);
        }
        Ok(!is_hidden_for_everyone(page, n)?)
    })
    .copied()
}

/// In the sequential focus order: focusable and its `tabindex` (when valid) is not negative.
pub fn is_tabbable(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(is_focusable(page, n)? && tabindex(page, n).is_none_or(|t| t >= 0))
}
