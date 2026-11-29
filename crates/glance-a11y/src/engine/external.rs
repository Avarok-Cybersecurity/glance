//! Aggregation of results the core did not evaluate itself: checks evaluated in the API layer
//! (custom JS checks, `frame-tested`) and nodes merged from several frames. The same outcome,
//! listing, impact and `resultTypes` rules as the core's own pass (docs/spec/results-semantics.md),
//! from one implementation. Node references are indexes into the request's node list.

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use super::EngineError;
use super::classify::{classify, keeps_all, summarize};
use super::dispatch::{CheckEval, NodeEval};
use super::meta::{Group, Impact};
use super::options::ResultGroup;
use super::rule::{CheckOutcome, Tri};
use crate::results::{NodeResult, RuleResult};
use crate::snapshot::NodeId;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    pub result_types: Option<Vec<ResultGroup>>,
    pub rules: Vec<RuleIn>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuleIn {
    pub review_on_fail: bool,
    pub nodes: Vec<NodeIn>,
}

/// A node with its raw check values, or one a frame's core pass already classified.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum NodeIn {
    Evaluated {
        checks: Vec<CheckIn>,
    },
    Classified {
        outcome: NodeResult,
        impact: Option<Impact>,
    },
}

/// A check value: `true`, `false` or `null` (cannot tell), with its effective impact.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckIn {
    pub group: Group,
    pub result: Option<bool>,
    pub impact: Option<Impact>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NodeOut {
    pub index: usize,
    pub impact: Option<Impact>,
    /// Per list (`any`, `all`, `none`): indexes, within that list, of the checks listed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listed: Option<[Vec<usize>; 3]>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RuleOut {
    pub result: RuleResult,
    pub impact: Option<Impact>,
    pub passes: Vec<NodeOut>,
    pub incomplete: Vec<NodeOut>,
    pub violations: Vec<NodeOut>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Response {
    pub rules: Vec<RuleOut>,
}

const GROUPS: [Group; 3] = [Group::Any, Group::All, Group::None];

fn as_eval(checks: &[CheckIn]) -> NodeEval {
    let tri = |v: Option<bool>| match v {
        Some(true) => Tri::True,
        Some(false) => Tri::False,
        None => Tri::Undefined,
    };
    NodeEval {
        node: NodeId(0),
        checks: checks
            .iter()
            .map(|c| CheckEval {
                id: "",
                group: c.group,
                outcome: CheckOutcome::bare(tri(c.result)),
            })
            .collect(),
    }
}

/// Outcome, impact and listing of an evaluated node; listing indexes are rebased per list.
fn evaluated(
    checks: &[CheckIn],
    review_on_fail: bool,
) -> (NodeResult, Option<Impact>, [Vec<usize>; 3]) {
    let (outcome, listed) = classify(&as_eval(checks), review_on_fail);
    let impact = (outcome != NodeResult::Passed)
        .then(|| {
            listed
                .iter()
                .flatten()
                .filter_map(|&i| checks[i].impact)
                .max()
        })
        .flatten();
    let rebased = core::array::from_fn(|gi| {
        let in_group: Vec<usize> = (0..checks.len())
            .filter(|&i| checks[i].group == GROUPS[gi])
            .collect();
        listed[gi]
            .iter()
            .filter_map(|i| in_group.iter().position(|j| j == i))
            .collect()
    });
    (outcome, impact, rebased)
}

fn rule(r: &RuleIn, result_types: &Option<Vec<ResultGroup>>) -> RuleOut {
    let mut out = RuleOut {
        result: RuleResult::Inapplicable,
        impact: None,
        passes: Vec::new(),
        incomplete: Vec::new(),
        violations: Vec::new(),
    };
    for (index, n) in r.nodes.iter().enumerate() {
        let (outcome, impact, listed) = match n {
            NodeIn::Evaluated { checks } => {
                let (o, i, l) = evaluated(checks, r.review_on_fail);
                (o, i, Some(l))
            }
            NodeIn::Classified { outcome, impact } => (*outcome, *impact, None),
        };
        let (bucket, group) = match outcome {
            NodeResult::Passed => (&mut out.passes, ResultGroup::Passes),
            NodeResult::CantTell => (&mut out.incomplete, ResultGroup::Incomplete),
            NodeResult::Failed => (&mut out.violations, ResultGroup::Violations),
        };
        if !bucket.is_empty() && !keeps_all(result_types, group) {
            continue;
        }
        bucket.push(NodeOut {
            index,
            impact,
            listed,
        });
    }
    let impacts = |ns: &[NodeOut]| ns.iter().map(|n| n.impact).collect::<Vec<_>>();
    (out.result, out.impact) = summarize(
        &impacts(&out.violations),
        &impacts(&out.incomplete),
        out.passes.len(),
    );
    out
}

pub fn aggregate(req: &Request) -> Response {
    Response {
        rules: req
            .rules
            .iter()
            .map(|r| rule(r, &req.result_types))
            .collect(),
    }
}

/// JSON in, JSON out: what the wasm binding exposes.
pub fn aggregate_json(json: &str) -> Result<String, EngineError> {
    let req: Request = serde_json::from_str(json)
        .map_err(|e| EngineError::new(alloc::format!("aggregate request: {e}")))?;
    serde_json::to_string(&aggregate(&req))
        .map_err(|e| EngineError::new(alloc::format!("aggregate response: {e}")))
}
