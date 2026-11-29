//! `axe.commons` members that need the core's facts (docs/spec/api-utils.md), answering for one
//! row of a snapshot through glance_a11y::facts. The JS wrappers are in js/src/commons/.

use glance_a11y::facts::{at, focus, name, roles, visibility};
use glance_a11y::host::HostError;
use glance_a11y::page::Page;
use glance_a11y::snapshot::{NodeId, Snapshot};
use serde::Deserialize;
use wasm_bindgen::prelude::*;

use crate::{JsHost, WasmHost};

fn host_error(e: HostError) -> JsError {
    JsError::new(&e.to_string())
}

/// Runs `f` on the row's node in a page over the snapshot and the live host.
fn with_node<T>(
    snapshot: &[u8],
    host: &JsHost,
    row: u32,
    f: impl FnOnce(&Page<'_>, NodeId) -> Result<T, HostError>,
) -> Result<T, JsError> {
    let snap = Snapshot::from_bytes(snapshot).map_err(|e| JsError::new(&e.to_string()))?;
    if row as usize >= snap.len() {
        return Err(JsError::new(&format!(
            "commons: row {row} is not in the snapshot"
        )));
    }
    let mut h = WasmHost(host);
    let page = Page::new(&snap, &mut h);
    f(&page, NodeId(row)).map_err(host_error)
}

#[wasm_bindgen(js_name = commonsImplicitRole)]
pub fn commons_implicit_role(
    snapshot: &[u8],
    host: &JsHost,
    row: u32,
) -> Result<Option<String>, JsError> {
    with_node(snapshot, host, row, |p, n| {
        Ok(roles::implicit_role(p, n)?.map(String::from))
    })
}

/// The name `aria-labelledby` gives, else `aria-label`'s, else none.
#[wasm_bindgen(js_name = commonsAriaLabel)]
pub fn commons_aria_label(
    snapshot: &[u8],
    host: &JsHost,
    row: u32,
) -> Result<Option<String>, JsError> {
    with_node(snapshot, host, row, |p, n| {
        let by = name::labelledby_text(p, n)?;
        if !by.is_empty() {
            return Ok(Some(by));
        }
        Ok(name::aria_label(p, n).map(String::from))
    })
}

#[wasm_bindgen(js_name = commonsRoleType)]
pub fn commons_role_type(
    snapshot: &[u8],
    host: &JsHost,
    row: u32,
) -> Result<Option<String>, JsError> {
    with_node(snapshot, host, row, |p, n| {
        Ok(roles::get_role_type(p, n)?.map(|t| String::from(t.as_str())))
    })
}

#[wasm_bindgen(js_name = commonsIsFocusable)]
pub fn commons_is_focusable(snapshot: &[u8], host: &JsHost, row: u32) -> Result<bool, JsError> {
    with_node(snapshot, host, row, focus::is_focusable)
}

#[wasm_bindgen(js_name = commonsIsNativelyFocusable)]
pub fn commons_is_natively_focusable(
    snapshot: &[u8],
    host: &JsHost,
    row: u32,
) -> Result<bool, JsError> {
    with_node(snapshot, host, row, |p, n| {
        Ok(focus::is_natively_focusable(p, n))
    })
}

/// The legacy `isVisible(el, screenReader)` (concepts-visibility.md): on screen when
/// `screenReader` is false; with it, rendered and not under `aria-hidden` (opacity, clipping,
/// position and `inert` ignored).
#[wasm_bindgen(js_name = commonsIsVisible)]
pub fn commons_is_visible(
    snapshot: &[u8],
    host: &JsHost,
    row: u32,
    screen_reader: bool,
) -> Result<bool, JsError> {
    with_node(snapshot, host, row, |p, n| {
        if !screen_reader {
            return visibility::is_visible_on_screen(p, n);
        }
        if visibility::is_hidden_for_everyone(p, n)? {
            return Ok(false);
        }
        let snap = p.snapshot();
        let mut chain = core::iter::once(n).chain(snap.ancestors(n));
        Ok(!chain.any(|a| snap.is_element(a) && at::has_aria_hidden_true(p, a)))
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TextOptionsIn {
    in_control_context: bool,
    in_labelled_by_context: bool,
}

#[wasm_bindgen(js_name = commonsAccessibleText)]
pub fn commons_accessible_text(
    snapshot: &[u8],
    host: &JsHost,
    row: u32,
    options: &str,
) -> Result<String, JsError> {
    let o: TextOptionsIn = serde_json::from_str(options)
        .map_err(|e| JsError::new(&format!("accessibleText options: {e}")))?;
    let opts = name::TextOptions {
        in_control_context: o.in_control_context,
        in_labelled_by_context: o.in_labelled_by_context,
    };
    with_node(snapshot, host, row, |p, n| {
        name::accessible_text(p, n, opts)
    })
}

/// `aria.getRoleType` for a role name: a pure lookup in the role tables, no tree needed.
#[wasm_bindgen(js_name = roleTypeOf)]
pub fn role_type_of(role: &str) -> Option<String> {
    glance_a11y::aria::role_type(role.trim()).map(|t| String::from(t.as_str()))
}
