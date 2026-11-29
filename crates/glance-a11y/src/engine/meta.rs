//! Types of the generated rule metadata (crate::generated::rules_meta, from rules.json).

use serde::{Deserialize, Serialize};

use crate::generated::rules_meta::{CHECKS, RULES};

/// Impact levels, ordered from least to most severe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Impact {
    Minor,
    Moderate,
    Serious,
    Critical,
}

/// The check list a check belongs to in its rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    Any,
    All,
    None,
}

/// A check of a rule, with the list it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckRef {
    pub id: &'static str,
    pub group: Group,
}

/// Rule metadata the core needs; the rest of rules.json is read by the API layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleMeta {
    pub id: &'static str,
    pub impact: Impact,
    pub page_level: bool,
    /// Applies only in the window the run started in (the initiator), never inside frames:
    /// observed for document-title and html-has-lang in the differential suite.
    pub top_window_only: bool,
    pub implemented: bool,
    pub checks: &'static [CheckRef],
}

/// Check metadata: its default options as JSON text (`null` when it has none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckMeta {
    pub id: &'static str,
    pub default_options: &'static str,
}

pub fn rule_meta(id: &str) -> Option<&'static RuleMeta> {
    RULES.iter().find(|r| r.id == id)
}

pub fn check_meta(id: &str) -> Option<&'static CheckMeta> {
    CHECKS.iter().find(|c| c.id == id)
}
