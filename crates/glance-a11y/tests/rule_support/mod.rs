//! Runs one rule over a hand-built page and summarises its result for the name and form rule
//! tests. Dev-only.
#![allow(dead_code)]

use glance_a11y::RunOptions;
use glance_a11y::snapshot::NodeId;
use serde_json::Value;

use super::support::{Builder, ReplayHost, page};

/// One reported check: its group, id, data and number of related nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct Reported {
    pub group: String,
    pub id: String,
    pub data: Value,
    pub related: usize,
}

/// A rule's outcome and, per reported node in result order, its checks.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub result: String,
    pub nodes: Vec<(String, Vec<Reported>)>,
}

impl Outcome {
    /// The checks of the first node.
    pub fn first(&self) -> &[Reported] {
        &self.nodes[0].1
    }

    /// The ids of the first node's checks.
    pub fn ids(&self) -> Vec<&str> {
        self.first().iter().map(|c| c.id.as_str()).collect()
    }

    /// The first node's check `id`.
    pub fn check(&self, id: &str) -> &Reported {
        self.first().iter().find(|c| c.id == id).unwrap()
    }

    /// The groups (passes/violations/incomplete) of every node, in result order.
    pub fn groups(&self) -> Vec<&str> {
        self.nodes.iter().map(|(g, _)| g.as_str()).collect()
    }
}

fn reported(node: &Value) -> Vec<Reported> {
    ["any", "all", "none"]
        .iter()
        .flat_map(|g| {
            node[g].as_array().unwrap().iter().map(move |c| Reported {
                group: (*g).to_string(),
                id: c["id"].as_str().unwrap().to_string(),
                data: c["data"].clone(),
                related: c["related"].as_array().map_or(0, Vec::len),
            })
        })
        .collect()
}

/// Builds a page under `<body>`, runs `rule` alone and summarises the result.
pub fn run(rule: &str, build: impl FnOnce(&mut Builder, NodeId, &mut ReplayHost)) -> Outcome {
    let (mut b, body) = page(Some("en"));
    let mut host = ReplayHost::new().with_default_style();
    build(&mut b, body, &mut host);
    let snap = b.build();
    let opts = RunOptions::for_rules(&[rule]).unwrap();
    let out = glance_a11y::run(&snap, &mut host, &opts).unwrap();
    let json: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
    let r = &json["rules"][0];
    let mut nodes = Vec::new();
    for g in ["passes", "violations", "incomplete"] {
        for n in r[g].as_array().into_iter().flatten() {
            nodes.push((g.to_string(), reported(n)));
        }
    }
    Outcome {
        result: r["result"].as_str().unwrap().to_string(),
        nodes,
    }
}

/// `run` over one element with `attrs` and optional text under `<body>`.
pub fn one_el(rule: &str, tag: &str, attrs: &[(&str, &str)], text: Option<&str>) -> Outcome {
    run(rule, |b, body, _| {
        let n = b.el(Some(body), tag, attrs);
        if let Some(t) = text {
            b.text(n, t);
        }
    })
}
