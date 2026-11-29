//! Rule selection and the single dispatch walk in flattened document order.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::EngineError;
use super::meta::{Group, RuleMeta};
use super::options::{CheckRun, RuleRun, RunOptions};
use super::registry;
use super::rule::{Check, CheckError, CheckOutcome, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

/// A rule chosen for this run, with its enabled checks resolved.
pub(crate) struct Selected<'o> {
    pub rule: &'static Rule,
    pub meta: &'static RuleMeta,
    pub run: &'o RuleRun,
    pub checks: Vec<(&'static Check, Group, &'o CheckRun)>,
}

/// One evaluated check on one node.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckEval {
    pub id: &'static str,
    pub group: Group,
    pub outcome: CheckOutcome,
}

/// One node a rule applied to, with its evaluated checks in declared order.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeEval {
    pub node: NodeId,
    pub checks: Vec<CheckEval>,
}

/// An exception inside a rule: where, in which method, and what.
pub(crate) struct RuleFailure {
    pub node: NodeId,
    pub method: String,
    pub error: CheckError,
}

pub(crate) struct RuleEval {
    pub nodes: Vec<NodeEval>,
    pub failure: Option<RuleFailure>,
}

pub(crate) fn select(options: &RunOptions) -> Result<Vec<Selected<'_>>, EngineError> {
    let mut out = Vec::with_capacity(options.rules.len());
    for run in &options.rules {
        let (rule, meta) =
            registry::lookup(&run.id).ok_or_else(|| EngineError::unknown_rule(&run.id))?;
        if (meta.page_level && !options.page) || (meta.top_window_only && !options.initiator) {
            continue;
        }
        let mut checks = Vec::with_capacity(meta.checks.len());
        for cref in meta.checks {
            let check = rule
                .checks
                .iter()
                .find(|c| c.id == cref.id)
                .ok_or_else(|| {
                    EngineError::new(format!(
                        "rule `{}` has no implementation of check `{}`",
                        run.id, cref.id
                    ))
                })?;
            let settings = options
                .checks
                .get(cref.id)
                .ok_or_else(|| EngineError::unknown_check(cref.id))?;
            if settings.enabled {
                checks.push((check, cref.group, settings));
            }
        }
        out.push(Selected {
            rule,
            meta,
            run,
            checks,
        });
    }
    Ok(out)
}

pub(crate) fn walk(page: &Page<'_>, selected: &[Selected<'_>]) -> Vec<RuleEval> {
    let snap = page.snapshot();
    let mut evals: Vec<RuleEval> = selected
        .iter()
        .map(|_| RuleEval {
            nodes: Vec::new(),
            failure: None,
        })
        .collect();
    for n in snap.nodes().filter(|&n| snap.in_context(n)) {
        for (sel, eval) in selected.iter().zip(evals.iter_mut()) {
            if eval.failure.is_some() || (sel.checks.is_empty() && !sel.run.raw) {
                continue;
            }
            match (sel.rule.applies)(page, n) {
                Ok(false) => {}
                Ok(true) => evaluate(page, sel, n, eval),
                Err(error) => fail(eval, n, String::from("#matches"), error),
            }
        }
    }
    for (sel, eval) in selected.iter().zip(evals.iter_mut()) {
        if let (Some(after), None) = (sel.rule.after, &eval.failure) {
            after(page, &mut eval.nodes);
        }
    }
    evals
}

fn evaluate(page: &Page<'_>, sel: &Selected<'_>, n: NodeId, eval: &mut RuleEval) {
    let mut checks = Vec::with_capacity(sel.checks.len());
    for (check, group, settings) in &sel.checks {
        match (check.evaluate)(page, n, &settings.options) {
            Ok(outcome) => checks.push(CheckEval {
                id: check.id,
                group: *group,
                outcome,
            }),
            Err(error) => return fail(eval, n, format!("{}#evaluate", check.id), error),
        }
    }
    eval.nodes.push(NodeEval { node: n, checks });
}

/// A thrown rule keeps only the node it failed on (docs/spec/results-shape.md, error).
fn fail(eval: &mut RuleEval, node: NodeId, method: String, error: CheckError) {
    eval.nodes.clear();
    eval.failure = Some(RuleFailure {
        node,
        method,
        error,
    });
}
