//! Embedded controls (accname steps 2C/2E): while recursing, or for the element itself in
//! control context, a control contributes its value instead of its name.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Walk, content, element_text};
use crate::facts::focus::input_type_is;
use crate::facts::roles::role;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

const RANGE_ROLES: [&str; 5] = ["slider", "spinbutton", "scrollbar", "progressbar", "meter"];

/// Roles whose element contributes a value, not a name, when embedded in a label or name.
fn is_embedded_role(r: &str) -> bool {
    matches!(r, "textbox" | "searchbox" | "combobox" | "listbox") || RANGE_ROLES.contains(&r)
}

/// True when `n` is an embedded control (a value-bearing widget). A label naming such a control
/// skips it; a labelled button keeps its own name inside the label text.
pub(crate) fn is_embedded_control(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(role(page, n)?.is_some_and(is_embedded_role))
}

/// The value of `n` when it is an embedded control; `None` otherwise.
pub(crate) fn embedded_value(
    page: &Page<'_>,
    n: NodeId,
    walk: Walk,
) -> Result<Option<String>, HostError> {
    let snap = page.snapshot();
    // A hidden field carries data, not text: its value is never part of a name, though its
    // `title` still is (observed: conformance/cases/label/72-labelledby-hidden-input.html).
    if snap.is_html(n, "input") && input_type_is(page, n, "hidden") {
        return Ok(None);
    }
    let Some(r) = role(page, n)?.filter(|r| is_embedded_role(r)) else {
        return Ok(None);
    };
    let native_value = || snap.value(n).map(String::from);
    Ok(match r {
        "textbox" | "searchbox" => Some(match native_value() {
            Some(v) => v,
            None => content(page, n, walk.child())?,
        }),
        "combobox" | "listbox" if snap.is_html(n, "select") => {
            Some(selected_text(page, n, walk, |o| snap.selected(o))?)
        }
        "combobox" | "listbox" => match native_value() {
            Some(v) => Some(v),
            None => Some(selected_text(page, n, walk, |o| {
                snap.attr(o, "aria-selected")
                    .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
            })?),
        },
        _ => Some(
            snap.attr(n, "aria-valuenow")
                .map(|v| String::from(v.trim()))
                .or_else(native_value)
                .unwrap_or_default(),
        ),
    })
}

/// The text of the selected options among `n`'s descendants, joined with a space. An option
/// contributes its content.
fn selected_text(
    page: &Page<'_>,
    n: NodeId,
    walk: Walk,
    selected: impl Fn(NodeId) -> bool,
) -> Result<String, HostError> {
    let snap = page.snapshot();
    let mut parts = Vec::new();
    let mut stack: Vec<NodeId> = snap.children(n).collect();
    stack.reverse();
    while let Some(c) = stack.pop() {
        let is_option = snap.is_html(c, "option") || role(page, c)? == Some("option");
        if is_option && selected(c) {
            parts.push(element_text(page, c, walk.child())?);
            continue;
        }
        let mut kids: Vec<NodeId> = snap.children(c).collect();
        kids.reverse();
        stack.extend(kids);
    }
    Ok(parts.join(" "))
}
