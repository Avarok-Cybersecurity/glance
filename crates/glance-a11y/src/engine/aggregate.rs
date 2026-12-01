//! Outcomes, check listing, impacts and result types (docs/spec/results-semantics.md).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use super::classify::{classify, keeps_all, summarize};
use super::dispatch::{CheckEval, NodeEval, RuleEval, Selected};
use super::meta::Impact;
use super::options::{ResultGroup, RunOptions};
use super::rule::Tri;
use crate::page::Page;
use crate::results::{
    CheckOut, EvaluatedCheckOut, EvaluatedOut, NodeOut, NodeResult, RelatedOut, RuleErrorOut,
    RuleOut, RuleResult, RunOutput,
};
use crate::select::Paths;
use crate::snapshot::NodeId;

/// Id of the pseudo-check listed on the node a rule threw on.
pub const ERROR_OCCURRED: &str = "error-occurred";

/// Related-node paths, each computed once per run: many nodes name the same related node
/// (every link of a paragraph names the paragraph).
struct Related<'p, 'a> {
    paths: &'p Paths<'a>,
    seen: RefCell<BTreeMap<NodeId, RelatedOut>>,
}

impl Related<'_, '_> {
    fn get(&self, n: NodeId) -> RelatedOut {
        if let Some(r) = self.seen.borrow().get(&n) {
            return r.clone();
        }
        let r = self.paths.related(n);
        self.seen.borrow_mut().insert(n, r.clone());
        r
    }
}

pub(crate) fn results(
    page: &Page<'_>,
    selected: &[Selected<'_>],
    evals: Vec<RuleEval>,
    o: &RunOptions,
) -> RunOutput {
    let paths = Paths::new(page.snapshot(), o);
    let related = Related {
        paths: &paths,
        seen: RefCell::new(BTreeMap::new()),
    };
    let keep_all = |g: ResultGroup| keeps_all(&o.result_types, g);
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
            evaluated: None,
        };
        if let (true, None) = (sel.run.raw, &eval.failure) {
            rule.evaluated = Some(
                eval.nodes
                    .into_iter()
                    .map(|n| evaluated(&related, n))
                    .collect(),
            );
            out.push(rule);
            continue;
        }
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
        for mut node in eval.nodes {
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
                    .map(|i| check_out(&related, &mut node.checks[i], impact))
                    .collect::<Vec<_>>()
            });
            let any_listed = lists.iter().any(|l| !l.is_empty());
            let node_impact = (outcome != NodeResult::Passed && any_listed).then_some(impact);
            bucket.push(paths.node(node.node, outcome, node_impact, lists));
        }
        let impacts = |ns: &[NodeOut]| ns.iter().map(|n| n.impact).collect::<Vec<_>>();
        (rule.result, rule.impact) = summarize(
            &impacts(&rule.violations),
            &impacts(&rule.incomplete),
            rule.passes.len(),
        );
        out.push(rule);
    }
    RunOutput { rules: out }
}

fn evaluated(related: &Related<'_, '_>, n: NodeEval) -> EvaluatedOut {
    let checks = n
        .checks
        .into_iter()
        .map(|c| EvaluatedCheckOut {
            id: c.id,
            group: c.group,
            result: match c.outcome.result {
                Tri::True => Some(true),
                Tri::False => Some(false),
                Tri::Undefined => None,
            },
            data: c.outcome.data,
            related: c.outcome.related.iter().map(|&r| related.get(r)).collect(),
        })
        .collect();
    EvaluatedOut {
        node: related.get(n.node),
        checks,
    }
}

/// The listed check, its data moved out of the evaluation (each check is listed once).
fn check_out(memo: &Related<'_, '_>, c: &mut CheckEval, impact: Impact) -> CheckOut {
    let related = c.outcome.related.iter().map(|&r| memo.get(r)).collect();
    CheckOut {
        id: c.id,
        impact,
        data: core::mem::take(&mut c.outcome.data),
        related,
    }
}
