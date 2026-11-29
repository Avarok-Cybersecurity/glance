//! Pure classification: check values -> node outcome and listed checks, rule-level result and
//! impact, `resultTypes` (docs/spec/results-semantics.md). Shared by the core's own pass and
//! by results evaluated outside it (super::external).

use alloc::vec::Vec;

use super::dispatch::{CheckEval, NodeEval};
use super::meta::{Group, Impact};
use super::options::ResultGroup;
use super::rule::Tri;
use crate::results::{NodeResult, RuleResult};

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
pub(super) fn classify(node: &NodeEval, review_on_fail: bool) -> (NodeResult, [Vec<usize>; 3]) {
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

/// Whether a group keeps every node (`resultTypes`), else only its first.
pub(super) fn keeps_all(result_types: &Option<Vec<ResultGroup>>, g: ResultGroup) -> bool {
    result_types.as_ref().is_none_or(|t| t.contains(&g))
}

/// Rule-level result and impact from its nodes' impacts per group: the highest failed-node
/// impact, else the highest cantTell-node impact (docs/spec/results-semantics.md, Impacts).
pub(super) fn summarize(
    violations: &[Option<Impact>],
    incomplete: &[Option<Impact>],
    passes: usize,
) -> (RuleResult, Option<Impact>) {
    let max = |xs: &[Option<Impact>]| xs.iter().flatten().max().copied();
    let impact = max(violations).or_else(|| max(incomplete));
    let result = if !violations.is_empty() {
        RuleResult::Failed
    } else if !incomplete.is_empty() {
        RuleResult::CantTell
    } else if passes > 0 {
        RuleResult::Passed
    } else {
        RuleResult::Inapplicable
    };
    (result, impact)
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
