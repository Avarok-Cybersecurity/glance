//! Aggregation of results evaluated outside the core (JS checks, frame-tested, frame merges).

use glance_a11y::engine::external::aggregate_json;
use serde_json::{Value, json};

fn run(req: Value) -> Value {
    serde_json::from_str(&aggregate_json(&req.to_string()).expect("aggregates")).unwrap()
}

fn checks(any: &[Option<bool>], all: &[Option<bool>], none: &[Option<bool>]) -> Value {
    let mut out = Vec::new();
    for (group, vals) in [("any", any), ("all", all), ("none", none)] {
        for v in vals {
            out.push(json!({ "group": group, "result": v, "impact": "serious" }));
        }
    }
    json!({ "checks": out })
}

#[test]
fn evaluated_nodes_follow_the_listing_table() {
    let t = Some(true);
    let f = Some(false);
    let u = None;
    let rule = json!({ "reviewOnFail": false, "nodes": [
        checks(&[t, f], &[t, t], &[f, f]),
        checks(&[t, t], &[f, t], &[t, f]),
        checks(&[u, f], &[t, t], &[f, f]),
    ]});
    let out = run(json!({ "resultTypes": null, "rules": [rule] }));
    let r = &out["rules"][0];
    assert_eq!(r["result"], "failed");
    assert_eq!(r["impact"], "serious");
    assert_eq!(
        r["passes"][0],
        json!({ "index": 0, "impact": null, "listed": [[0], [0, 1], [0, 1]] })
    );
    assert_eq!(
        r["violations"][0],
        json!({ "index": 1, "impact": "serious", "listed": [[], [0], [0]] })
    );
    assert_eq!(
        r["incomplete"][0],
        json!({ "index": 2, "impact": "serious", "listed": [[0], [], []] })
    );
}

#[test]
fn review_on_fail_turns_failures_into_cant_tell() {
    let rule = json!({ "reviewOnFail": true, "nodes": [checks(&[Some(false)], &[], &[])] });
    let r = &run(json!({ "resultTypes": null, "rules": [rule] }))["rules"][0];
    assert_eq!(r["result"], "cantTell");
    assert_eq!(r["violations"], json!([]));
    assert_eq!(r["incomplete"][0]["listed"], json!([[0], [], []]));
}

#[test]
fn checks_without_impact_leave_the_node_impact_null() {
    let node = json!({ "checks": [{ "group": "all", "result": false, "impact": null }] });
    let r =
        &run(json!({ "resultTypes": null, "rules": [{ "reviewOnFail": false, "nodes": [node] }] }))
            ["rules"][0];
    assert_eq!(r["violations"][0]["impact"], Value::Null);
    assert_eq!(r["impact"], Value::Null);
}

#[test]
fn classified_nodes_keep_their_outcome_and_set_the_rule_impact() {
    let nodes = json!([
        { "outcome": "cantTell", "impact": "critical" },
        { "outcome": "failed", "impact": "minor" },
        { "outcome": "passed", "impact": null },
    ]);
    let r =
        &run(json!({ "resultTypes": null, "rules": [{ "reviewOnFail": false, "nodes": nodes }] }))
            ["rules"][0];
    assert_eq!(r["result"], "failed");
    assert_eq!(
        r["impact"], "minor",
        "incomplete nodes do not raise a failing rule's impact"
    );
    assert_eq!(r["incomplete"][0]["index"], 0);
}

#[test]
fn result_types_keep_one_node_in_unlisted_groups() {
    let nodes = json!([
        { "outcome": "failed", "impact": "minor" },
        { "outcome": "failed", "impact": "minor" },
        { "outcome": "passed", "impact": null },
        { "outcome": "passed", "impact": null },
    ]);
    let r = &run(
        json!({ "resultTypes": ["passes"], "rules": [{ "reviewOnFail": false, "nodes": nodes }] }),
    )["rules"][0];
    assert_eq!(r["violations"].as_array().unwrap().len(), 1);
    assert_eq!(r["passes"].as_array().unwrap().len(), 2);
}

#[test]
fn no_nodes_is_inapplicable_and_bad_requests_are_errors() {
    let r = &run(json!({ "resultTypes": null, "rules": [{ "reviewOnFail": false, "nodes": [] }] }))
        ["rules"][0];
    assert_eq!(r["result"], "inapplicable");
    assert!(aggregate_json(r#"{"resultTypes":null}"#).is_err());
    assert!(aggregate_json(r#"{"resultTypes":null,"rules":[{"reviewOnFail":false,"nodes":[{"outcome":"nope","impact":null}]}]}"#).is_err());
}
