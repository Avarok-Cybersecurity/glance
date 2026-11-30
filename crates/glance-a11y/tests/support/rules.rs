//! Running one rule over a hand-built page and reading its core output.

use glance_a11y::RunOptions;
use glance_a11y::snapshot::NodeId;
use serde_json::Value;

use super::{Builder, ReplayHost, page};

/// Runs `rule` with rules.json defaults, each `(check, options)` pair replacing that check's
/// options, over `<html lang=en><body>` plus what `build` adds. Returns the rule's output.
pub fn run_rule(
    rule: &str,
    options: &[(&str, Value)],
    build: impl FnOnce(&mut Builder, NodeId, &mut ReplayHost),
) -> Value {
    let (mut b, body) = page(Some("en"));
    let mut host = ReplayHost::new().with_default_style();
    build(&mut b, body, &mut host);
    let snap = b.build();
    let mut opts = RunOptions::for_rules(&[rule]).unwrap();
    for (check, o) in options {
        opts.checks.get_mut(*check).unwrap().options = o.clone();
    }
    let out = glance_a11y::run(&snap, &mut host, &opts).unwrap();
    serde_json::from_str::<Value>(&out.to_json().unwrap()).unwrap()["rules"][0].clone()
}

/// The rule's `result` (`passed`, `failed`, `cantTell`, `inapplicable`).
pub fn result(r: &Value) -> &str {
    r["result"].as_str().unwrap()
}

/// Every node of every result group, in passes, incomplete, violations order.
pub fn all_nodes(r: &Value) -> Vec<&Value> {
    ["passes", "incomplete", "violations"]
        .iter()
        .flat_map(|g| r[g].as_array().into_iter().flatten())
        .collect()
}

/// The `(list, check id, data)` the first node lists.
pub fn listed(r: &Value) -> Vec<(String, String, Value)> {
    let Some(n) = all_nodes(r).first().copied() else {
        return Vec::new();
    };
    ["any", "all", "none"]
        .iter()
        .flat_map(|g| {
            n[g].as_array().unwrap().iter().map(|c| {
                (
                    g.to_string(),
                    c["id"].as_str().unwrap().to_string(),
                    c["data"].clone(),
                )
            })
        })
        .collect()
}

/// The data of `check` on the first node, when it is listed there.
pub fn data(r: &Value, check: &str) -> Option<Value> {
    listed(r)
        .into_iter()
        .find(|(_, id, _)| id == check)
        .map(|(_, _, d)| d)
}
