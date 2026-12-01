//! ARIA attribute, role, hidden and context rules (docs/spec/rules-aria-*.md), with the
//! applicability helpers they share.

pub mod allowed_attr;
pub mod braille_equivalent;
pub mod conditional_attr;
pub mod deprecated_role;
pub mod hidden_body;
pub mod hidden_focus;
pub mod prohibited_attr;
pub mod required_attr;
pub mod required_children;
pub mod required_parent;
pub mod roledescription;
pub mod roles;
pub mod valid_attr;
pub mod valid_attr_value;

use crate::engine::rule::CheckError;
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The element's attributes whose name begins with `aria-` (exactly as stored), in order.
pub fn aria_attrs<'a>(page: &Page<'a>, n: NodeId) -> impl Iterator<Item = (&'a str, &'a str)> {
    page.snapshot()
        .attrs(n)
        .filter(|(name, _)| name.starts_with("aria-"))
}

/// The shared selection of the attribute rules: an element with at least one `aria-*`
/// attribute that assistive technology can reach (rules-aria-00-conventions.md), never a
/// `<slot>` (observed: conformance/cases/aria-prohibited-attr/92-area-slot.html).
pub fn has_aria_attr_and_visible(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_element(n)
        && !page.snapshot().is_html(n, "slot")
        && aria_attrs(page, n).next().is_some()
        && !is_hidden_for_at(page, n)?)
}

/// A check option that lists attribute names: an array of strings, or `null` for none.
pub fn name_list<'o>(
    check: &str,
    options: &'o serde_json::Value,
) -> Result<alloc::vec::Vec<&'o str>, CheckError> {
    match options {
        serde_json::Value::Null => Ok(alloc::vec::Vec::new()),
        serde_json::Value::Array(items) => items
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or_else(|| CheckError::bad_options(check, "expected attribute names"))
            })
            .collect(),
        _ => Err(CheckError::bad_options(check, "expected an array")),
    }
}

/// An attribute as the ARIA checks report it: `name="value"`, the value verbatim.
pub fn attr_pair(name: &str, value: &str) -> alloc::string::String {
    alloc::format!("{name}=\"{value}\"")
}

/// `singular` for one listed item, `plural` for more.
pub fn plural_key(count: usize) -> &'static str {
    if count == 1 { "singular" } else { "plural" }
}

/// An element with a `role` attribute, visible to assistive technology.
pub fn has_role_attr_and_visible(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_element(n) && snap.attr(n, "role").is_some() && !is_hidden_for_at(page, n)?)
}
