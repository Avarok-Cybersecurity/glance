//! Aggregation of results the core did not evaluate itself: checks evaluated in the API layer
//! (custom JS checks, `frame-tested`) and nodes merged from several frames. The same outcome,
//! listing, impact and `resultTypes` rules as the core's own pass (docs/spec/results-semantics.md),
//! from one implementation. Node references are indexes into the request's node list.

use alloc::string::String;
use alloc::vec::Vec;
use serde::Serialize;

use super::EngineError;
use super::classify::{classify, keeps_all, summarize};
use super::dispatch::{CheckEval, NodeEval};
use super::meta::{Group, Impact};
use super::options::ResultGroup;
use super::rule::{CheckOutcome, Tri};
use crate::results::{NodeResult, RuleResult};
use crate::snapshot::NodeId;

#[derive(Debug, Clone)]
pub struct Request {
    pub result_types: Option<Vec<ResultGroup>>,
    pub rules: Vec<RuleIn>,
}

#[derive(Debug, Clone)]
pub struct RuleIn {
    pub review_on_fail: bool,
    pub nodes: Vec<Vec<CheckIn>>,
}

/// A check value: `true`, `false` or `null` (cannot tell), with its effective impact.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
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
    pub listed: [Vec<usize>; 3],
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
        let (outcome, impact, listed) = evaluated(n, r.review_on_fail);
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

const RESULTS: [Option<bool>; 3] = [Some(false), Some(true), None];
const IMPACTS: [Option<Impact>; 5] = [
    None,
    Some(Impact::Minor),
    Some(Impact::Moderate),
    Some(Impact::Serious),
    Some(Impact::Critical),
];
const CODES: usize = GROUPS.len() * RESULTS.len() * IMPACTS.len();

fn check_code(code: u32) -> Option<CheckIn> {
    let i = usize::try_from(code).ok().filter(|&i| i < CODES)?;
    let per_group = RESULTS.len() * IMPACTS.len();
    Some(CheckIn {
        group: GROUPS[i / per_group],
        result: RESULTS[i % per_group / IMPACTS.len()],
        impact: IMPACTS[i % IMPACTS.len()],
    })
}

/// The packed request's check codes: code `i` is the check at index `i`. The API layer builds
/// its encoder from this table, so the layout has one source.
pub fn check_codes() -> Vec<CheckIn> {
    (0..CODES as u32).filter_map(check_code).collect()
}

/// Reads the packed request: `[rules, (reviewOnFail 0|1, nodes, (checks, code*)*)*]`.
fn unpack(words: &[u32], result_types: Option<Vec<ResultGroup>>) -> Result<Request, EngineError> {
    let bad = |what: &str| EngineError::new(alloc::format!("aggregate request: {what}"));
    let mut at = words.iter().copied();
    let mut next = |what: &str| at.next().ok_or_else(|| bad(what));
    let rules = (0..next("rule count")?)
        .map(|_| {
            let review_on_fail = match next("reviewOnFail")? {
                0 => false,
                1 => true,
                v => return Err(bad(&alloc::format!("reviewOnFail {v}"))),
            };
            let nodes = (0..next("node count")?)
                .map(|_| {
                    (0..next("check count")?)
                        .map(|_| {
                            let c = next("check code")?;
                            check_code(c).ok_or_else(|| bad(&alloc::format!("check code {c}")))
                        })
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(RuleIn {
                review_on_fail,
                nodes,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if at.next().is_some() {
        return Err(bad("words after the last rule"));
    }
    Ok(Request {
        result_types,
        rules,
    })
}

/// Packed request and JSON `resultTypes` in, JSON out: what the wasm binding exposes.
pub fn aggregate_packed_json(words: &[u32], result_types: &str) -> Result<String, EngineError> {
    let types = serde_json::from_str(result_types)
        .map_err(|e| EngineError::new(alloc::format!("aggregate resultTypes: {e}")))?;
    serde_json::to_string(&aggregate(&unpack(words, types)?))
        .map_err(|e| EngineError::new(alloc::format!("aggregate response: {e}")))
}
