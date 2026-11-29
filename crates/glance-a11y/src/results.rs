//! Raw results, already aggregated and ordered, as JSON for the API layer
//! (docs/design/08-core-contract.md 8.6). Node references are snapshot rows; the API layer maps
//! them to elements for `html` and `element`.

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::engine::meta::Impact;

/// One frame level of a `target` or `ancestry`: a selector, or host selectors then the
/// selector inside the innermost shadow root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum SelectorPath {
    Plain(String),
    Shadow(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RuleResult {
    Passed,
    Failed,
    CantTell,
    Inapplicable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NodeResult {
    Passed,
    Failed,
    CantTell,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RelatedOut {
    pub node: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Vec<SelectorPath>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ancestry: Option<Vec<SelectorPath>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xpath: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CheckOut {
    pub id: &'static str,
    pub impact: Impact,
    pub data: Value,
    pub related: Vec<RelatedOut>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NodeOut {
    pub node: u32,
    pub result: NodeResult,
    pub impact: Option<Impact>,
    pub any: Vec<CheckOut>,
    pub all: Vec<CheckOut>,
    pub none: Vec<CheckOut>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Vec<SelectorPath>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ancestry: Option<Vec<SelectorPath>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xpath: Option<Vec<String>>,
}

/// An exception inside the rule; the API layer builds the public `error` object from it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RuleErrorOut {
    pub name: String,
    pub message: String,
    pub method: String,
    pub node: u32,
}

/// A check's raw value on an applicable node of a `raw` rule (`null` = cannot tell).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EvaluatedCheckOut {
    pub id: &'static str,
    pub group: crate::engine::meta::Group,
    pub result: Option<bool>,
    pub data: Value,
    pub related: Vec<RelatedOut>,
}

/// An applicable node of a `raw` rule, with every enabled check's value in declared order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EvaluatedOut {
    #[serde(flatten)]
    pub node: RelatedOut,
    pub checks: Vec<EvaluatedCheckOut>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleOut {
    pub id: String,
    pub result: RuleResult,
    pub impact: Option<Impact>,
    pub page_level: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RuleErrorOut>,
    pub passes: Vec<NodeOut>,
    pub incomplete: Vec<NodeOut>,
    pub violations: Vec<NodeOut>,
    /// `raw` rules only: the applicable nodes, unclassified; the groups stay empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evaluated: Option<Vec<EvaluatedOut>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunOutput {
    pub rules: Vec<RuleOut>,
}

impl RunOutput {
    pub fn to_json(&self) -> Result<String, crate::engine::EngineError> {
        serde_json::to_string(self)
            .map_err(|e| crate::engine::EngineError::new(alloc::format!("results: {e}")))
    }
}
