//! Bindings the API layer calls outside a rule run: aggregation of results evaluated in JS or
//! merged across frames, selectors of chosen rows, the hidden-element filter for rules whose
//! checks run in JS, and the hidden-frame filter (js/src/api/, js/src/frames/).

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
pub fn aggregate(request: &[u32], result_types: &str) -> Result<String, JsError> {
    glance_a11y::engine::external::aggregate_packed_json(request, result_types)
        .map_err(|e| JsError::new(&e.message))
}

/// The aggregation request's check codes, as JSON: code `i` is entry `i`.
#[wasm_bindgen(js_name = aggregateCodes)]
pub fn aggregate_codes() -> Result<String, JsError> {
    serde_json::to_string(&glance_a11y::engine::external::check_codes())
        .map_err(|e| JsError::new(&e.to_string()))
}

/// `target`, `ancestry` and `xpath` of `rows` (glance_a11y::select::paths_json).
#[wasm_bindgen]
pub fn paths(snapshot_bytes: &[u8], flags: &str, rows: &[u32]) -> Result<String, JsError> {
    let snap = snapshot(snapshot_bytes)?;
    glance_a11y::select::paths_json(&snap, flags, rows).map_err(|e| JsError::new(&e.message))
}

/// One byte per row, 1 when `fact` holds for it.
fn flag_rows(
    snapshot_bytes: &[u8],
    rows: &[u32],
    host: &JsHost,
    fact: fn(&Page<'_>, NodeId) -> Result<bool, glance_a11y::host::HostError>,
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
            fact(&page, NodeId(r))
                .map(u8::from)
                .map_err(|e| JsError::new(&e.to_string()))
        })
        .collect()
}

/// One byte per row: 1 when the row is hidden for everyone (a rule's `excludeHidden` filter).
#[wasm_bindgen]
pub fn hidden(snapshot_bytes: &[u8], rows: &[u32], host: &JsHost) -> Result<Vec<u8>, JsError> {
    flag_rows(snapshot_bytes, rows, host, is_hidden_for_everyone)
}

/// One byte per row: 1 when the row is hidden from assistive technology (`aria-hidden`,
/// `inert` or hidden for everyone): the frames a run skips (frames/15, frames/16).
#[wasm_bindgen(js_name = hiddenForAt)]
pub fn hidden_for_at(
    snapshot_bytes: &[u8],
    rows: &[u32],
    host: &JsHost,
) -> Result<Vec<u8>, JsError> {
    flag_rows(snapshot_bytes, rows, host, is_hidden_for_at)
}
