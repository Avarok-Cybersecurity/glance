//! Registry, options and snapshot validation.

mod support;

use glance_a11y::RunOptions;
use glance_a11y::generated::rules_meta::RULES;
use glance_a11y::rules::ALL;
use glance_a11y::snapshot::{DecodeError, Snapshot};
use serde_json::Value;
use support::{ReplayHost, page};

#[test]
fn registry_matches_rules_json() {
    for rule in ALL {
        let meta = RULES
            .iter()
            .find(|m| m.id == rule.id)
            .expect("rule in rules.json");
        assert!(
            meta.implemented,
            "{} is registered but rules.json says implemented: false",
            rule.id
        );
        let ids: Vec<&str> = rule.checks.iter().map(|c| c.id).collect();
        let meta_ids: Vec<&str> = meta.checks.iter().map(|c| c.id).collect();
        assert_eq!(ids, meta_ids, "{}: checks differ from rules.json", rule.id);
    }
    for meta in RULES.iter().filter(|m| m.implemented) {
        assert!(
            ALL.iter().any(|r| r.id == meta.id),
            "{} marked implemented but not in rules::ALL",
            meta.id
        );
    }
}

#[test]
fn unknown_and_unimplemented_rules_are_errors() {
    assert!(RunOptions::for_rules(&["nope"]).is_err());
    let Some(unimplemented) = RULES.iter().find(|m| !m.implemented).map(|m| m.id) else {
        return;
    };
    let (b, _) = page(Some("en"));
    let opts = RunOptions::for_rules(&[unimplemented]).unwrap();
    let err = glance_a11y::run(&b.build(), &mut ReplayHost::new(), &opts).unwrap_err();
    assert!(err.message.contains(unimplemented));
}

#[test]
fn options_json_requires_every_field() {
    assert!(RunOptions::from_json(r#"{"rules":[]}"#).is_err());
    let ok = r#"{"rules":[],"checks":{},"page":true,"initiator":true,"inFocusOrder":true,"hostShown":true,"selectors":true,"ancestry":false,"xpath":false,"absolutePaths":false,"resultTypes":null,"fast":false}"#;
    assert!(RunOptions::from_json(ok).is_ok());
}

#[test]
fn missing_check_settings_reject_the_run() {
    let (b, _) = page(Some("en"));
    let mut opts = RunOptions::for_rules(&["html-has-lang"]).unwrap();
    opts.checks.clear();
    assert!(glance_a11y::run(&b.build(), &mut ReplayHost::new(), &opts).is_err());
}

#[test]
fn a_rule_whose_checks_are_all_disabled_is_inapplicable() {
    let (b, _) = page(None);
    let mut opts = RunOptions::for_rules(&["html-has-lang"]).unwrap();
    opts.checks.get_mut("has-lang").unwrap().enabled = false;
    let out = glance_a11y::run(&b.build(), &mut ReplayHost::new(), &opts).unwrap();
    let v: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
    assert_eq!(v["rules"][0]["result"], "inapplicable");
    assert_eq!(v["rules"][0]["passes"], serde_json::json!([]));
}

#[test]
fn review_on_fail_turns_violations_into_incomplete() {
    let (b, _) = page(None);
    let mut opts = RunOptions::for_rules(&["html-has-lang"]).unwrap();
    opts.rules[0].review_on_fail = true;
    let out = glance_a11y::run(&b.build(), &mut ReplayHost::new(), &opts).unwrap();
    let v: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
    assert_eq!(v["rules"][0]["result"], "cantTell");
    assert_eq!(v["rules"][0]["impact"], "serious");
}

#[test]
fn result_types_keep_one_node_in_unlisted_groups() {
    let (mut b, body) = page(Some("en"));
    for _ in 0..3 {
        b.el(Some(body), "blink", &[]);
    }
    let mut opts = RunOptions::for_rules(&["blink"]).unwrap();
    opts.result_types = Some(vec![glance_a11y::engine::options::ResultGroup::Passes]);
    let out = glance_a11y::run(
        &b.build(),
        &mut ReplayHost::new().with_default_style(),
        &opts,
    )
    .unwrap();
    assert_eq!(out.rules[0].violations.len(), 1);
    opts.result_types = None;
    let (mut b, body) = page(Some("en"));
    for _ in 0..3 {
        b.el(Some(body), "blink", &[]);
    }
    let out = glance_a11y::run(
        &b.build(),
        &mut ReplayHost::new().with_default_style(),
        &opts,
    )
    .unwrap();
    assert_eq!(out.rules[0].violations.len(), 3);
}

#[test]
fn malformed_buffers_are_rejected() {
    assert_eq!(
        Snapshot::from_bytes(b"GLS1").unwrap_err(),
        DecodeError::Truncated { needed: 4 }
    );
    assert_eq!(
        Snapshot::from_bytes(b"NOPE\x01\0\0\0").unwrap_err(),
        DecodeError::Header
    );
}

#[test]
fn raw_rules_report_applicable_nodes_with_check_values() {
    let (b, _) = page(Some("en"));
    let snap = b.build();
    let mut opts = RunOptions::for_rules(&["html-has-lang"]).unwrap();
    opts.rules[0].raw = true;
    // html-has-lang's applicability reads the root's visibility, so styles answer.
    let mut host = ReplayHost::new().with_default_style();
    let out = glance_a11y::run(&snap, &mut host, &opts).unwrap();
    let json: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
    let rule = &json["rules"][0];
    assert_eq!(rule["passes"], serde_json::json!([]));
    let ev = &rule["evaluated"][0];
    assert_eq!(ev["node"], 0);
    assert_eq!(ev["target"], serde_json::json!(["html"]));
    assert_eq!(ev["checks"][0]["id"], "has-lang");
    assert_eq!(ev["checks"][0]["group"], "any");
    assert_eq!(ev["checks"][0]["result"], true);

    opts.checks.get_mut("has-lang").unwrap().enabled = false;
    let out = glance_a11y::run(&snap, &mut host, &opts).unwrap();
    let json: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
    assert_eq!(
        json["rules"][0]["evaluated"][0]["checks"],
        serde_json::json!([]),
        "applies with no checks"
    );

    opts.rules[0].raw = false;
    let out = glance_a11y::run(&snap, &mut ReplayHost::new(), &opts).unwrap();
    let json: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
    assert_eq!(
        json["rules"][0]["result"], "inapplicable",
        "a classified rule without checks"
    );
    assert!(json["rules"][0].get("evaluated").is_none());
}

#[test]
fn top_window_rules_are_left_out_inside_frames() {
    let (b, _) = page(None);
    let snap = b.build();
    let mut opts = RunOptions::for_rules(&["html-has-lang", "blink"]).unwrap();
    let ids = |opts: &RunOptions| -> Vec<String> {
        let out = glance_a11y::run(&snap, &mut ReplayHost::new(), opts).unwrap();
        let json: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
        json["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(ids(&opts), ["html-has-lang", "blink"]);
    opts.initiator = false;
    assert_eq!(
        ids(&opts),
        ["blink"],
        "html-has-lang applies only in the top window"
    );
}
