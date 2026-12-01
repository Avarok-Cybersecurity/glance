//! The engine: registry, one dispatch walk, check evaluation and result aggregation.

mod aggregate;
mod classify;
mod dispatch;
pub mod external;
pub mod meta;
pub mod options;
pub mod registry;
pub mod rule;

use alloc::string::String;
use core::fmt;

pub use dispatch::{CheckEval, NodeEval};
pub use options::RunOptions;

use crate::host::Host;
use crate::page::Page;
use crate::results::RunOutput;
use crate::snapshot::Snapshot;

/// A problem with the run request itself (not with a rule): it rejects the whole run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError {
    pub message: String,
}

impl EngineError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
    pub fn unknown_rule(id: &str) -> Self {
        Self::new(alloc::format!("glance does not implement rule `{id}`"))
    }
    pub fn unknown_check(id: &str) -> Self {
        Self::new(alloc::format!("no settings for check `{id}`"))
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// Runs the selected rules over the snapshot and returns aggregated, ordered results.
pub fn run(
    snap: &Snapshot,
    host: &mut dyn Host,
    options: &RunOptions,
) -> Result<RunOutput, EngineError> {
    let selected = dispatch::select(options)?;
    let page = Page::new(snap, host)
        .run_in(
            options.initiator,
            options.in_focus_order,
            options.host_shown,
        )
        .fast_mode(options.fast);
    let evals = dispatch::walk(&page, &selected);
    Ok(aggregate::results(&page, &selected, evals, options))
}
