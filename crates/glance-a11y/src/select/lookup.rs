//! Selectors of chosen rows on request: what the API layer needs outside a rule run
//! (frame selectors, `DqElement`, `nodeSerializer`, nodes of checks evaluated in JS).

use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;

use super::Paths;
use crate::engine::EngineError;
use crate::results::RelatedOut;
use crate::snapshot::{NodeId, Snapshot};

/// Which selector kinds to generate; every field is required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PathFlags {
    pub selectors: bool,
    pub ancestry: bool,
    pub xpath: bool,
    pub absolute_paths: bool,
}

/// `[{ node, target?, ancestry?, xpath? }]` for each row, in the order given.
pub fn paths_json(snap: &Snapshot, flags_json: &str, rows: &[u32]) -> Result<String, EngineError> {
    let flags: PathFlags = serde_json::from_str(flags_json)
        .map_err(|e| EngineError::new(alloc::format!("path flags: {e}")))?;
    let paths = Paths::from_flags(snap, &flags);
    let mut out: Vec<RelatedOut> = Vec::with_capacity(rows.len());
    for &row in rows {
        let n = NodeId(row);
        if row as usize >= snap.len() || !snap.is_element(n) {
            return Err(EngineError::new(alloc::format!(
                "paths: row {row} is not an element of the snapshot"
            )));
        }
        out.push(paths.related(n));
    }
    serde_json::to_string(&out).map_err(|e| EngineError::new(alloc::format!("paths: {e}")))
}
