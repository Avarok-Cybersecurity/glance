//! Running one rule over a hand-built page and summarising its result, for rule tests.

use glance_a11y::RunOptions;
use glance_a11y::snapshot::{NodeId, Snapshot};
use serde_json::Value;

use super::{Builder, ReplayHost, page};

/// One node of a rule result: its group (`passes`, `violations`, `incomplete`) and its listed
/// checks as `(list, id, data, related count)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub group: String,
    pub checks: Vec<(String, String, Value, usize)>,
}

impl Node {
    pub fn ids(&self) -> Vec<&str> {
        self.checks.iter().map(|c| c.1.as_str()).collect()
    }
    pub fn data(&self, id: &str) -> Value {
        self.checks.iter().find(|c| c.1 == id).unwrap().2.clone()
    }
    pub fn related(&self, id: &str) -> usize {
        self.checks.iter().find(|c| c.1 == id).unwrap().3
    }
}

/// The rule's JSON result over `snap`, with rules.json defaults changed by `tune`.
pub fn result(
    rule: &str,
    snap: &Snapshot,
    host: &mut ReplayHost,
    tune: impl FnOnce(&mut RunOptions),
) -> Value {
    let mut opts = RunOptions::for_rules(&[rule]).unwrap();
    tune(&mut opts);
    let out = glance_a11y::run(snap, host, &opts).unwrap();
    serde_json::from_str::<Value>(&out.to_json().unwrap()).unwrap()["rules"][0].clone()
}

/// The rule's outcome and its nodes, passes first, then incomplete, then violations.
pub fn summary(r: &Value) -> (String, Vec<Node>) {
    let mut nodes = Vec::new();
    for g in ["passes", "incomplete", "violations"] {
        for n in r[g].as_array().unwrap() {
            let mut checks = Vec::new();
            for list in ["any", "all", "none"] {
                for c in n[list].as_array().unwrap() {
                    checks.push((
                        list.to_string(),
                        c["id"].as_str().unwrap().to_string(),
                        c["data"].clone(),
                        c["related"].as_array().unwrap().len(),
                    ));
                }
            }
            nodes.push(Node {
                group: g.to_string(),
                checks,
            });
        }
    }
    (r["result"].as_str().unwrap().to_string(), nodes)
}

/// Builds `<html lang=en><head><body>…` with `build`, then runs `rule` with defaults.
pub fn check_page(
    rule: &str,
    build: impl FnOnce(&mut Builder, NodeId, &mut ReplayHost),
) -> (String, Vec<Node>) {
    check_page_with(rule, build, |_| {})
}

/// As [`check_page`], with the run options changed by `tune`.
pub fn check_page_with(
    rule: &str,
    build: impl FnOnce(&mut Builder, NodeId, &mut ReplayHost),
    tune: impl FnOnce(&mut RunOptions),
) -> (String, Vec<Node>) {
    let (mut b, body) = page(Some("en"));
    let mut host = ReplayHost::new().with_default_style();
    build(&mut b, body, &mut host);
    let snap = b.build();
    summary(&result(rule, &snap, &mut host, tune))
}
