//! Recordings made by scripts/record-snapshot.mjs, decoded for replay.

use serde::Deserialize;

use super::replay::{Recording, ReplayHost};

/// A snapshot recorded by scripts/record-snapshot.mjs: the collector's tables, its string
/// table and the eager host answers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recorded {
    pub strings: Vec<String>,
    pub tables: glance_a11y::generated::snapshot_columns::Tables,
    pub host: Recording,
}

/// Decodes a recording into its snapshot and a host that replays it.
pub fn load(json: &str) -> (glance_a11y::snapshot::Snapshot, ReplayHost) {
    let rec: Recorded = serde_json::from_str(json).unwrap();
    let strings = glance_a11y::snapshot::StringTable::from_strings(&rec.strings).unwrap();
    let snap = glance_a11y::snapshot::Snapshot::from_parts(rec.tables, strings).unwrap();
    (snap, ReplayHost::from_recording(&rec.host))
}
