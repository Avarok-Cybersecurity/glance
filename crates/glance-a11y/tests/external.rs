//! Aggregation of results evaluated outside the core (JS checks, frame-tested, frame merges),
//! through the packed request the API layer sends.

use glance_a11y::engine::external::{aggregate_packed_json, check_codes};
use serde_json::{Value, json};

/// Packs readable rules (`{reviewOnFail, nodes: [{checks: [{group, result, impact}]}]}`) with
/// the core's own code table, as the API layer does.
fn pack(rules: &Value) -> Vec<u32> {
    let table: Vec<Value> = check_codes()
        .iter()
        .map(|c| serde_json::to_value(c).unwrap())
        .collect();
    let rules = rules.as_array().unwrap();
    let mut out = vec![rules.len() as u32];
    for r in rules {
        let nodes = r["nodes"].as_array().unwrap();
        out.extend([
            u32::from(r["reviewOnFail"].as_bool().unwrap()),
            nodes.len() as u32,
        ]);
        for n in nodes {
            let checks = n["checks"].as_array().unwrap();
            out.push(checks.len() as u32);
            out.extend(
                checks
                    .iter()
                    .map(|c| table.iter().position(|t| t == c).unwrap() as u32),
            );
        }
    }
    out
}

fn run_with(result_types: &str, rules: Value) -> Value {
    serde_json::from_str(&aggregate_packed_json(&pack(&rules), result_types).expect("aggregates"))
        .unwrap()
}

fn run(rules: Value) -> Value {
    run_with("null", rules)
}

fn check(group: &str, result: Option<bool>, impact: Option<&str>) -> Value {
    json!({ "group": group, "result": result, "impact": impact })
}

fn checks(any: &[Option<bool>], all: &[Option<bool>], none: &[Option<bool>]) -> Value {
    let mut out = Vec::new();
    for (group, vals) in [("any", any), ("all", all), ("none", none)] {
        out.extend(vals.iter().map(|&v| check(group, v, Some("serious"))));
    }
    json!({ "checks": out })
}

#[test]
fn every_check_has_exactly_one_code() {
    let table: Vec<Value> = check_codes()
        .iter()
        .map(|c| serde_json::to_value(c).unwrap())
        .collect();
    assert_eq!(table.len(), 3 * 3 * 5);
    for (i, c) in table.iter().enumerate() {
        assert_eq!(table.iter().position(|t| t == c), Some(i), "{c} twice");
    }
}

#[test]
fn evaluated_nodes_follow_the_listing_table() {
    let (t, f, u) = (Some(true), Some(false), None);
    let rule = json!({ "reviewOnFail": false, "nodes": [
        checks(&[t, f], &[t, t], &[f, f]),
        checks(&[t, t], &[f, t], &[t, f]),
        checks(&[u, f], &[t, t], &[f, f]),
    ]});
    let r = &run(json!([rule]))["rules"][0];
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
    let r = &run(json!([rule]))["rules"][0];
    assert_eq!(r["result"], "cantTell");
    assert_eq!(r["violations"], json!([]));
    assert_eq!(r["incomplete"][0]["listed"], json!([[0], [], []]));
}

#[test]
fn checks_without_impact_leave_the_node_impact_null() {
    let node = json!({ "checks": [check("all", Some(false), None)] });
    let r = &run(json!([{ "reviewOnFail": false, "nodes": [node] }]))["rules"][0];
    assert_eq!(r["violations"][0]["impact"], Value::Null);
    assert_eq!(r["impact"], Value::Null);
}

#[test]
fn incomplete_nodes_do_not_raise_a_failing_rule_impact() {
    let nodes = json!([
        { "checks": [check("any", None, Some("critical"))] },
        { "checks": [check("all", Some(false), Some("minor"))] },
        { "checks": [check("all", Some(true), None)] },
    ]);
    let r = &run(json!([{ "reviewOnFail": false, "nodes": nodes }]))["rules"][0];
    assert_eq!(r["result"], "failed");
    assert_eq!(r["impact"], "minor");
    assert_eq!(r["incomplete"][0]["index"], 0);
}

#[test]
fn result_types_keep_one_node_in_unlisted_groups() {
    let fail = json!({ "checks": [check("all", Some(false), Some("minor"))] });
    let pass = json!({ "checks": [check("all", Some(true), None)] });
    let rules = json!([{ "reviewOnFail": false, "nodes": [fail, fail, pass, pass] }]);
    let r = &run_with(r#"["passes"]"#, rules)["rules"][0];
    assert_eq!(r["violations"].as_array().unwrap().len(), 1);
    assert_eq!(r["passes"].as_array().unwrap().len(), 2);
}

#[test]
fn no_nodes_is_inapplicable() {
    let r = &run(json!([{ "reviewOnFail": false, "nodes": [] }]))["rules"][0];
    assert_eq!(r["result"], "inapplicable");
}

#[test]
fn malformed_requests_are_errors() {
    for bad in [
        vec![],               // no rule count
        vec![1],              // rule header cut short
        vec![1, 2, 0],        // reviewOnFail is not 0 or 1
        vec![1, 0, 1],        // node missing
        vec![1, 0, 1, 2, 0],  // check missing
        vec![1, 0, 1, 1, 45], // no such code
        vec![1, 0, 0, 7],     // trailing words
    ] {
        assert!(
            aggregate_packed_json(&bad, "null").is_err(),
            "{bad:?} accepted"
        );
    }
    assert!(aggregate_packed_json(&[0], "nope").is_err());
    assert!(aggregate_packed_json(&[0], "null").is_ok());
}
