//! Dev-only probe (conformance/selectors/): reads pages recorded by js/dev/select-probe-entry.ts
//! as a JSON array on stdin and prints, per page, every element's `target`, `ancestry`, `xpath`
//! and absolute target, keyed by the probe id the page planted. Not part of any shipped build.
//!   cargo run --release --example select_probe < pages.json > glance.json

use std::io::{Read, Write};
use std::time::Instant;

use glance_a11y::RunOptions;
use glance_a11y::generated::snapshot_columns::Tables;
use glance_a11y::results::SelectorPath;
use glance_a11y::select::Paths;
use glance_a11y::snapshot::{NodeId, Snapshot, StringTable};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Page {
    strings: Vec<String>,
    tables: Tables,
    /// Row -> probe id, or -1 for rows without one (text nodes).
    pids: Vec<i64>,
}

fn level(p: &SelectorPath) -> Value {
    match p {
        SelectorPath::Plain(s) => json!(s),
        SelectorPath::Shadow(v) => json!(v),
    }
}

fn levels(v: &[SelectorPath]) -> Value {
    Value::Array(v.iter().map(level).collect())
}

fn options(absolute: bool) -> RunOptions {
    let mut o = RunOptions::for_rules(&[]).expect("no rules always parses");
    o.ancestry = true;
    o.xpath = true;
    o.absolute_paths = absolute;
    o
}

fn probe(page: Page) -> Value {
    let strings = StringTable::from_strings(&page.strings).expect("string table");
    let snap = Snapshot::from_parts(page.tables, strings).expect("snapshot");
    let (plain, abs) = (options(false), options(true));
    let (p, pa) = (Paths::new(&snap, &plain), Paths::new(&snap, &abs));
    let elems: Vec<NodeId> = snap.nodes().filter(|&n| snap.is_element(n)).collect();
    let start = Instant::now();
    let _ = p.xpath(elems[0]);
    let build_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = Instant::now();
    let targets: Vec<Vec<SelectorPath>> = elems.iter().map(|&n| p.target(n)).collect();
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let mut out = serde_json::Map::new();
    let mut count = 0usize;
    for (&n, target) in elems.iter().zip(&targets) {
        let pid = page.pids[n.idx()];
        if pid < 0 {
            continue;
        }
        count += 1;
        out.insert(
            pid.to_string(),
            json!({
                "target": levels(target),
                "ancestry": levels(&p.ancestry(n)),
                "xpath": p.xpath(n),
                "absolute": levels(&pa.target(NodeId(n.0))),
            }),
        );
    }
    json!({ "nodes": out, "count": count, "elements": elems.len(), "targetMs": ms + build_ms, "indexMs": build_ms })
}

fn main() {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("read stdin");
    let pages: Vec<Page> = serde_json::from_str(&input).expect("pages JSON");
    let out: Vec<Value> = pages.into_iter().map(probe).collect();
    let mut stdout = std::io::stdout().lock();
    serde_json::to_writer(&mut stdout, &out).expect("write stdout");
    stdout.write_all(b"\n").expect("write stdout");
}
