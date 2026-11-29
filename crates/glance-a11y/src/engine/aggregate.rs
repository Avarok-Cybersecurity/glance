//! Outcomes, check listing, impacts and result types (docs/spec/results-semantics.md).

use alloc::string::String;
use alloc::vec::Vec;

use super::dispatch::{CheckEval, NodeEval, RuleEval, Selected};
use super::meta::{Group, Impact};
use super::options::{ResultGroup, RunOptions};
use super::rule::Tri;
use crate::page::Page;
use crate::results::{CheckOut, NodeOut, NodeResult, RuleErrorOut, RuleOut, RuleResult, RunOutput};
use crate::select::Paths;

/// Id of the pseudo-check listed on the node a rule threw on.
pub const ERROR_OCCURRED: &str = "error-occurred";

/// A check's answer mapped through its list (`none` inverts), and through `reviewOnFail`.
fn mapped(c: &CheckEval, review_on_fail: bool) -> NodeResult {
    let v = match (c.outcome.result, c.group) {
        (Tri::Undefined, _) => NodeResult::CantTell,
        (Tri::True, Group::None) | (Tri::False, Group::Any | Group::All) => NodeResult::Failed,
        _ => NodeResult::Passed,
    };
    if review_on_fail && v == NodeResult::Failed {
        NodeResult::CantTell
    } else {
        v
    }
}

fn group_status(values: &[NodeResult], group: Group) -> NodeResult {
    let has = |r| values.contains(&r);
    match group {
        Group::Any if values.is_empty() || has(NodeResult::Passed) => NodeResult::Passed,
        Group::Any if has(NodeResult::CantTell) => NodeResult::CantTell,
        Group::Any => NodeResult::Failed,
        _ if has(NodeResult::Failed) => NodeResult::Failed,
        _ if has(NodeResult::CantTell) => NodeResult::CantTell,
        _ => NodeResult::Passed,
    }
}

/// The node outcome and, per list, the indexes of the checks it lists.
fn classify(node: &NodeEval, review_on_fail: bool) -> (NodeResult, [Vec<usize>; 3]) {
    let groups = [Group::Any, Group::All, Group::None];
    let values: Vec<NodeResult> = node
        .checks
        .iter()
        .map(|c| mapped(c, review_on_fail))
        .collect();
    let of = |g: Group| -> Vec<usize> {
        (0..node.checks.len())
            .filter(|&i| node.checks[i].group == g)
            .collect()
    };
    let status =
        groups.map(|g| group_status(&of(g).iter().map(|&i| values[i]).collect::<Vec<_>>(), g));
    let outcome = if status.contains(&NodeResult::Failed) {
        NodeResult::Failed
    } else if status.contains(&NodeResult::CantTell) {
        NodeResult::CantTell
    } else {
        NodeResult::Passed
    };
    let listed = core::array::from_fn(|gi| {
        if groups[gi] == Group::Any && status[gi] != outcome {
            return Vec::new();
        }
        of(groups[gi])
            .into_iter()
            .filter(|&i| values[i] == outcome)
            .collect()
    });
    (outcome, listed)
}

pub(crate) fn results(
    page: &Page<'_>,
    selected: &[Selected<'_>],
    evals: Vec<RuleEval>,
    o: &RunOptions,
) -> RunOutput {
    let paths = Paths::new(page.snapshot(), o);
    let keep_all = |g: ResultGroup| o.result_types.as_ref().is_none_or(|t| t.contains(&g));
    let mut out = Vec::with_capacity(selected.len());
    for (sel, eval) in selected.iter().zip(evals) {
        let impact = sel.run.impact;
        let mut rule = RuleOut {
            id: String::from(sel.meta.id),
            result: RuleResult::Inapplicable,
            impact: None,
            page_level: sel.meta.page_level,
            error: None,
            passes: Vec::new(),
            incomplete: Vec::new(),
            violations: Vec::new(),
        };
        if let Some(f) = eval.failure {
            // The node the rule failed on, listing only the `error-occurred` pseudo-check
            // (docs/spec/rules-visual-00-conventions.md); the API layer fills its data.
            let check = CheckOut {
                id: ERROR_OCCURRED,
                impact,
                data: serde_json::Value::Null,
                related: Vec::new(),
            };
            let lists = [Vec::new(), Vec::new(), alloc::vec![check]];
            rule.incomplete
                .push(paths.node(f.node, NodeResult::CantTell, Some(impact), lists));
            rule.error = Some(RuleErrorOut {
                name: f.error.name,
                message: f.error.message,
                method: f.method,
                node: f.node.0,
            });
            rule.result = RuleResult::CantTell;
            rule.impact = Some(impact);
            out.push(rule);
            continue;
        }
        for node in eval.nodes {
            let (outcome, listed) = classify(&node, sel.run.review_on_fail);
            let (bucket, group) = match outcome {
                NodeResult::Passed => (&mut rule.passes, ResultGroup::Passes),
                NodeResult::CantTell => (&mut rule.incomplete, ResultGroup::Incomplete),
                NodeResult::Failed => (&mut rule.violations, ResultGroup::Violations),
            };
            if !bucket.is_empty() && !keep_all(group) {
                continue;
            }
            let lists = listed.map(|ix| {
                ix.into_iter()
                    .map(|i| check_out(&paths, &node.checks[i], impact))
                    .collect::<Vec<_>>()
            });
            let any_listed = lists.iter().any(|l| !l.is_empty());
            let node_impact = (outcome != NodeResult::Passed && any_listed).then_some(impact);
            bucket.push(paths.node(node.node, outcome, node_impact, lists));
        }
        let max = |ns: &[NodeOut]| ns.iter().filter_map(|n| n.impact).max();
        rule.impact = max(&rule.violations).or_else(|| max(&rule.incomplete));
        rule.result = if !rule.violations.is_empty() {
            RuleResult::Failed
        } else if !rule.incomplete.is_empty() {
            RuleResult::CantTell
        } else if !rule.passes.is_empty() {
            RuleResult::Passed
        } else {
            RuleResult::Inapplicable
        };
        out.push(rule);
    }
    RunOutput { rules: out }
}

fn check_out(paths: &Paths<'_>, c: &CheckEval, impact: Impact) -> CheckOut {
    let related = c
        .outcome
        .related
        .iter()
        .map(|&r| paths.related(r))
        .collect();
    CheckOut {
        id: c.id,
        impact,
        data: c.outcome.data.clone(),
        related,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::rule::CheckOutcome;
    use crate::snapshot::NodeId;

    fn node(any: &str, all: &str, none: &str) -> NodeEval {
        let mut checks = Vec::new();
        for (group, spec) in [(Group::Any, any), (Group::All, all), (Group::None, none)] {
            for (i, c) in spec.chars().enumerate() {
                let result = match c {
                    't' => Tri::True,
                    'f' => Tri::False,
                    _ => Tri::Undefined,
                };
                let id = ["c0", "c1"][i];
                checks.push(CheckEval {
                    id,
                    group,
                    outcome: CheckOutcome::bare(result),
                });
            }
        }
        NodeEval {
            node: NodeId(0),
            checks,
        }
    }

    type Row = (
        &'static str,
        &'static str,
        &'static str,
        bool,
        NodeResult,
        &'static [usize],
        &'static [usize],
        &'static [usize],
    );

    /// The table in docs/spec/results-semantics.md, "Which checks are listed on a node".
    #[test]
    fn listing_follows_the_spec_table() {
        use NodeResult::{CantTell as U, Failed as F, Passed as P};
        let rows: [Row; 11] = [
            ("tt", "tt", "ff", false, P, &[0, 1], &[2, 3], &[4, 5]),
            ("tf", "tt", "ff", false, P, &[0], &[2, 3], &[4, 5]),
            ("tt", "tt", "tf", false, F, &[], &[], &[4]),
            ("tt", "ft", "tf", false, F, &[], &[2], &[4]),
            ("tt", "ut", "ff", false, U, &[], &[2], &[]),
            ("uf", "tt", "ff", false, U, &[0], &[], &[]),
            ("uf", "ft", "ff", false, F, &[], &[2], &[]),
            ("ff", "ut", "uf", false, F, &[0, 1], &[], &[]),
            ("ut", "tt", "uf", false, U, &[], &[], &[4]),
            ("ff", "tt", "ff", true, U, &[0, 1], &[], &[]),
            ("uf", "tt", "ff", true, U, &[0, 1], &[], &[]),
        ];
        for (any, all, none, rof, want, la, ll, ln) in rows {
            let (got, listed) = classify(&node(any, all, none), rof);
            assert_eq!(got, want, "{any} {all} {none} {rof}");
            assert_eq!(
                [
                    listed[0].as_slice(),
                    listed[1].as_slice(),
                    listed[2].as_slice()
                ],
                [la, ll, ln]
            );
        }
    }

    #[test]
    fn empty_any_passes_and_none_inverts() {
        let (got, listed) = classify(&node("", "", "t"), false);
        assert_eq!(got, NodeResult::Failed);
        assert_eq!(listed[2], [0]);
        assert_eq!(classify(&node("", "", "f"), false).0, NodeResult::Passed);
    }
}
