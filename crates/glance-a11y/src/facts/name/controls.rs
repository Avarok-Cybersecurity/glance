//! Embedded controls (accname steps 2C/2E): while recursing, or for the element itself in
//! control context, a control contributes its value instead of its name.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Walk, content, element_text};
use crate::facts::roles::role;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

const RANGE_ROLES: [&str; 5] = ["slider", "spinbutton", "scrollbar", "progressbar", "meter"];

/// The value of `n` when it is an embedded control; `None` otherwise.
pub(crate) fn embedded_value(
    page: &Page<'_>,
    n: NodeId,
    walk: Walk,
) -> Result<Option<String>, HostError> {
    let snap = page.snapshot();
    let Some(r) = role(page, n)? else {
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
        _ if RANGE_ROLES.contains(&r) => Some(
            snap.attr(n, "aria-valuenow")
                .map(|v| String::from(v.trim()))
                .or_else(native_value)
                .unwrap_or_default(),
        ),
        _ => None,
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
