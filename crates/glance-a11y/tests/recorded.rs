//! Replays a snapshot recorded in Chromium by the collector (scripts/record-snapshot.mjs from
//! conformance/cases/blink/06-many.html), so the rules run without a browser. The expected
//! targets are those the differential suite showed the reference produces for that page.

mod support;

use glance_a11y::RunOptions;
use glance_a11y::generated::snapshot_columns::Tables;
use glance_a11y::results::{RuleResult, SelectorPath};
use glance_a11y::snapshot::{Snapshot, StringTable};
use serde::Deserialize;
use support::replay::{Recording, ReplayHost};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recorded {
    strings: Vec<String>,
    tables: Tables,
    host: Recording,
}

const BLINK_MANY: &str = include_str!("../../../conformance/snapshots/blink-many.json");

#[test]
fn recorded_page_replays_without_a_browser() {
    let rec: Recorded = serde_json::from_str(BLINK_MANY).unwrap();
    let snap =
        Snapshot::from_parts(rec.tables, StringTable::from_strings(&rec.strings).unwrap()).unwrap();
    let mut host = ReplayHost::from_recording(&rec.host);
    let mut opts = RunOptions::for_rules(&["blink", "document-title", "html-has-lang"]).unwrap();
    opts.xpath = true;
    let out = glance_a11y::run(&snap, &mut host, &opts).unwrap();
    let [blink, title, lang] = &out.rules[..] else {
        panic!("three rules")
    };
    assert_eq!(blink.result, RuleResult::Failed);
    let targets: Vec<(String, String)> = blink
        .violations
        .iter()
        .map(|n| {
            match (
                &n.target.as_ref().unwrap()[0],
                &n.xpath.as_ref().unwrap()[0],
            ) {
                (SelectorPath::Plain(t), x) => (t.clone(), x.clone()),
                other => panic!("unexpected {other:?}"),
            }
        })
        .collect();
    let want = [
        ("#b1", "//blink[@id='b1']"),
        (".x", "/html/body/main/div/blink"),
        (".y:nth-child(2)", "/html/body/main/div/blink[2]"),
        (
            "section:nth-child(3) > span > blink",
            "/html/body/main/section/span/blink",
        ),
        (
            "section:nth-child(4) > span > blink",
            "/html/body/main/section[2]/span/blink",
        ),
        ("a > blink", "/html/body/main/a/blink"),
    ];
    let want: Vec<(String, String)> = want
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    assert_eq!(targets, want);
    assert_eq!(title.result, RuleResult::Passed);
    assert_eq!(lang.result, RuleResult::Passed);
}
