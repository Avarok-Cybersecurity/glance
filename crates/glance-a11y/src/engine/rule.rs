//! What a rule file defines: a Rule with its applicability predicate and its checks.
//! Metadata (impact, tags, check lists, page level) is not repeated here: it comes from
//! rules.json through crate::engine::meta, matched by id.

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// A check's raw answer, as in the reference: `true`, `false` or `undefined` (cannot tell).
/// Its meaning depends on the list the check is in (docs/spec/results-semantics.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    True,
    False,
    Undefined,
}

/// Whatever a check records; `Value::Null` when it records nothing.
pub type Data = Value;

/// The key of the object that stands for JavaScript `undefined` in check data: the API layer
/// (js/src/api/undefined.ts, which must use the same key) replaces every such object with
/// `undefined`, so a data key can be present without a value, as the reference's are (for
/// example color-contrast's `shadowColor` when no shadow was used).
pub const UNDEFINED_KEY: &str = "$glance:undefined";

/// A data value the API layer turns into `undefined`.
pub fn undefined() -> Value {
    let mut m = serde_json::Map::new();
    m.insert(String::from(UNDEFINED_KEY), Value::Bool(true));
    Value::Object(m)
}

/// A check's options: rules.json defaults, replaced as a whole by `configure`.
pub type CheckOptions = Value;

#[derive(Debug, Clone, PartialEq)]
pub struct CheckOutcome {
    pub result: Tri,
    pub data: Data,
    pub related: Vec<NodeId>,
}

impl CheckOutcome {
    /// An outcome that records no data and no related nodes.
    pub fn bare(result: Tri) -> Self {
        Self {
            result,
            data: Value::Null,
            related: Vec::new(),
        }
    }

    pub fn with_data(result: Tri, data: Data) -> Self {
        Self {
            result,
            data,
            related: Vec::new(),
        }
    }
}

/// An exception inside a check or an applicability test. It becomes the rule's `error`
/// (docs/spec/results-shape.md); the rest of the run is unaffected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckError {
    /// The error's class name as JS would report it (`Error`, `TypeError`).
    pub name: String,
    pub message: String,
}

impl CheckError {
    pub fn new(name: &str, message: impl Into<String>) -> Self {
        Self {
            name: String::from(name),
            message: message.into(),
        }
    }

    /// Options that do not have the shape the check documents.
    pub fn bad_options(check: &str, why: &str) -> Self {
        Self::new(
            "TypeError",
            alloc::format!("{check}: invalid options: {why}"),
        )
    }
}

impl From<HostError> for CheckError {
    fn from(e: HostError) -> Self {
        Self::new("Error", alloc::format!("{e}"))
    }
}

pub type Evaluate = fn(&Page<'_>, NodeId, &CheckOptions) -> Result<CheckOutcome, CheckError>;
pub type Applies = fn(&Page<'_>, NodeId) -> Result<bool, CheckError>;

/// A check implementation, keyed by its id in rules.json.
pub struct Check {
    pub id: &'static str,
    pub evaluate: Evaluate,
}

/// A rule implementation. `checks` lists every check of the rule in rules.json order.
pub struct Rule {
    pub id: &'static str,
    /// The rule's selector, `matches` filter and hidden-element filter, as one predicate.
    pub applies: Applies,
    pub checks: &'static [Check],
    /// Whole-run reduction over the evaluated nodes (e.g. keep one node per duplicate id).
    pub after: Option<fn(&Page<'_>, &mut Vec<crate::engine::NodeEval>)>,
}
