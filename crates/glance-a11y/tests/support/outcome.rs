//! Running one rule over a hand-built snapshot and reading its results back.

pub mod link;

use glance_a11y::RunOptions;
use glance_a11y::snapshot::Snapshot;
use serde_json::Value;

use super::ReplayHost;

/// Runs `rule` with rules.json defaults, its check options replaced by `checks` (id, options).
pub fn run_rule(
    rule: &str,
    snap: &Snapshot,
    host: &mut ReplayHost,
    checks: &[(&str, Value)],
) -> Value {
    run_rule_in(false, rule, snap, host, checks)
}

/// `run_rule` in fast mode (`fast`) or exact mode.
pub fn run_rule_in(
    fast: bool,
    rule: &str,
    snap: &Snapshot,
    host: &mut ReplayHost,
    checks: &[(&str, Value)],
) -> Value {
    let mut opts = RunOptions::for_rules(&[rule]).unwrap();
    opts.fast = fast;
    for (id, o) in checks {
        opts.checks.get_mut(*id).unwrap().options = o.clone();
    }
    let out = glance_a11y::run(snap, host, &opts).unwrap();
    serde_json::from_str::<Value>(&out.to_json().unwrap()).unwrap()["rules"][0].clone()
}

/// Every evaluated node as (group, [(check id, data)]) in result order.
pub fn nodes(rule_result: &Value) -> Vec<(String, Vec<(String, Value)>)> {
    let mut out = Vec::new();
    for g in ["passes", "violations", "incomplete"] {
        for n in rule_result[g].as_array().into_iter().flatten() {
            let checks = ["any", "all", "none"]
                .iter()
                .flat_map(|k| n[*k].as_array().cloned().unwrap_or_default())
                .map(|c| (c["id"].as_str().unwrap().to_string(), c["data"].clone()))
                .collect();
            out.push((g.to_string(), checks));
        }
    }
    out
}
