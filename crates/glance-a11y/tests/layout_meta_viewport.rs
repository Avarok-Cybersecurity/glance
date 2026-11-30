//! meta-viewport over hand-built snapshots (docs/spec/rules-visual-layout.md).

mod support;

use glance_a11y::rules::layout::meta_viewport::{leading_number, offending_pair};
use serde_json::{Value, json};
use support::outcome::{nodes, run_rule};
use support::{ReplayHost, page};

fn one(content: Option<&str>, options: Option<Value>) -> (String, Value) {
    let (mut b, body) = page(Some("en"));
    let mut attrs = vec![("name", "viewport")];
    if let Some(c) = content {
        attrs.push(("content", c));
    }
    b.el(Some(body), "meta", &attrs);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let checks: Vec<(&str, Value)> = options.into_iter().map(|o| ("meta-viewport", o)).collect();
    let r = run_rule("meta-viewport", &snap, &mut host, &checks);
    let mut n = nodes(&r);
    assert_eq!(n.len(), 1, "{r}");
    let (group, checks) = n.remove(0);
    (group, checks[0].1.clone())
}

#[test]
fn zoom_locks_fail_with_the_normalised_pair() {
    assert_eq!(
        one(Some("user-scalable=no"), None),
        ("violations".into(), json!("user-scalable=no"))
    );
    assert_eq!(
        one(Some("MAXIMUM-SCALE = 1.0"), None),
        ("violations".into(), json!("maximum-scale=1.0"))
    );
    assert_eq!(
        one(
            Some("initial-scale=1, maximum-scale=1.0, user-scalable=no"),
            None
        )
        .1,
        json!("maximum-scale=1.0")
    );
    assert_eq!(
        one(Some("user-scalable=no; maximum-scale=1"), None).1,
        json!("user-scalable=no")
    );
    assert_eq!(
        one(Some("maximum-scale=yes"), None).1,
        json!("maximum-scale=yes")
    );
    assert_eq!(
        one(Some("maximum-scale=1=2"), None).1,
        json!("maximum-scale=1")
    );
}

#[test]
fn zoomable_pages_pass() {
    for c in [
        "width=device-width",
        "user-scalable=yes",
        "maximum-scale=2",
        "maximum-scale=-1",
        "maximum-scale=",
    ] {
        assert_eq!(one(Some(c), None), ("passes".into(), Value::Null), "{c}");
    }
    assert_eq!(one(None, None).0, "passes");
}

#[test]
fn scale_minimum_is_configurable_and_may_be_absent() {
    assert_eq!(
        one(Some("maximum-scale=3"), Some(json!({"scaleMinimum": 5}))).0,
        "violations"
    );
    assert_eq!(one(Some("maximum-scale=3"), Some(json!({}))).0, "passes");
    assert_eq!(
        one(Some("maximum-scale=yes"), Some(json!({}))).0,
        "violations"
    );
}

#[test]
fn numbers_parse_like_parse_float() {
    assert_eq!(leading_number("1.5x"), Some(1.5));
    assert_eq!(leading_number(".5"), Some(0.5));
    assert_eq!(leading_number("1e1"), Some(10.0));
    assert_eq!(leading_number("1."), Some(1.0));
    assert_eq!(leading_number("yes"), None);
    assert_eq!(offending_pair("width, =3, user-scalable", Some(2.0)), None);
}

#[test]
fn user_scalable_reads_as_a_number_and_device_sizes_are_ten() {
    let min = Some(json!({"scaleMinimum": 2}));
    for c in [
        "user-scalable=0.5",
        "user-scalable=-0.5",
        "user-scalable=foo",
        "user-scalable=no1",
    ] {
        assert_eq!(one(Some(c), min.clone()).0, "violations", "{c}");
    }
    for c in [
        "user-scalable=YES",
        "user-scalable=-1",
        "user-scalable=1x",
        "user-scalable=device-width",
        "maximum-scale=device-width",
        "maximum-scale=DEVICE-HEIGHT",
    ] {
        assert_eq!(one(Some(c), min.clone()).0, "passes", "{c}");
    }
}
