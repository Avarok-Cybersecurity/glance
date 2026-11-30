//! Bindings the API layer calls outside a rule run: aggregation of results evaluated in JS or
//! merged across frames, selectors of chosen rows, and the hidden-element filter for rules
//! whose checks run in JS (js/src/api/, js/src/frames/).

use glance_a11y::facts::at::is_hidden_for_at;
use glance_a11y::facts::visibility::is_hidden_for_everyone;
use glance_a11y::page::Page;
use glance_a11y::snapshot::{NodeId, Snapshot};
use wasm_bindgen::prelude::*;

use crate::{JsHost, WasmHost};

fn snapshot(bytes: &[u8]) -> Result<Snapshot, JsError> {
    Snapshot::from_bytes(bytes).map_err(|e| JsError::new(&e.to_string()))
}

/// Outcomes, listings, impacts and `resultTypes` for nodes evaluated outside the core
/// (glance_a11y::engine::external).
#[wasm_bindgen]
pub fn aggregate(request: &str) -> Result<String, JsError> {
    glance_a11y::engine::external::aggregate_json(request).map_err(|e| JsError::new(&e.message))
}

/// `target`, `ancestry` and `xpath` of `rows` (glance_a11y::select::paths_json).
#[wasm_bindgen]
pub fn paths(snapshot_bytes: &[u8], flags: &str, rows: &[u32]) -> Result<String, JsError> {
    let snap = snapshot(snapshot_bytes)?;
    glance_a11y::select::paths_json(&snap, flags, rows).map_err(|e| JsError::new(&e.message))
}

/// One byte per row: 1 when the row is hidden for everyone (a rule's `excludeHidden` filter),
/// or with `screen_reader` hidden from assistive technology (frames whose content is not tested).
#[wasm_bindgen]
pub fn hidden(
    snapshot_bytes: &[u8],
    rows: &[u32],
    host: &JsHost,
    screen_reader: bool,
) -> Result<Vec<u8>, JsError> {
    let snap = snapshot(snapshot_bytes)?;
    let mut h = WasmHost(host);
    let page = Page::new(&snap, &mut h);
    rows.iter()
        .map(|&r| {
            if r as usize >= snap.len() {
                return Err(JsError::new(&format!(
                    "hidden: row {r} is not in the snapshot"
                )));
            }
            let n = NodeId(r);
            let hidden = if screen_reader {
                is_hidden_for_at(&page, n)
            } else {
                is_hidden_for_everyone(&page, n)
            };
            hidden
                .map(u8::from)
                .map_err(|e| JsError::new(&e.to_string()))
        })
        .collect()
}
