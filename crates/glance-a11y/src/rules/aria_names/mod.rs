//! Accessible-name rules for custom ARIA widgets (docs/spec/rules-aria-names.md). Each selects
//! rendered, non-aria-hidden elements whose `role` attribute is exactly (whole value,
//! case-sensitive) one of its roles, leaving native interactive HTML elements to their own rules.

pub mod command_name;
pub mod input_field_name;
pub mod meter_name;
pub mod progressbar_name;
pub mod tab_name;
pub mod toggle_field_name;
pub mod tooltip_name;

use crate::engine::rule::CheckError;
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

/// `<button>`, `<a href>`, `<input>`, `<select>`, `<textarea>`, `<img>` and `<summary>`:
/// covered by their own rules whatever their role attribute (the last two observed).
fn is_native_interactive(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    ["button", "input", "select", "textarea", "img", "summary"]
        .iter()
        .any(|t| snap.is_html(n, t))
        || (snap.is_html(n, "a") && snap.attr(n, "href").is_some())
}

/// The selection every rule of the chapter shares.
pub(crate) fn has_exact_role(
    page: &Page<'_>,
    n: NodeId,
    roles: &[&str],
) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let Some(value) = snap.attr(n, "role") else {
        return Ok(false);
    };
    Ok(roles.contains(&value) && !is_native_interactive(page, n) && !is_hidden_for_at(page, n)?)
}
