//! css-orientation-lock over hand-built snapshots, and the rotation maths
//! (docs/spec/rules-visual-layout.md).

mod support;

use glance_a11y::css::angles::{
    angle_degrees, locks_orientation, rotate_property, transform_rotations,
};
use glance_a11y::host::{MediaStyleRule, StyleSheets};
use serde_json::{Value, json};
use support::outcome::run_rule;
use support::{ReplayHost, page};

fn rule(context: &str, selector: &str, style: &str) -> MediaStyleRule {
    MediaStyleRule {
        scope: None,
        context: vec![context.into()],
        selector: selector.into(),
        style: style.into(),
    }
}

/// Runs the rule over a page whose `body` the selector `body` matches.
fn run(
    readable: u32,
    unreadable: u32,
    rules: Vec<MediaStyleRule>,
    options: Option<Value>,
) -> Value {
    let (b, body) = page(Some("en"));
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.sheets = Some(StyleSheets {
        readable,
        unreadable,
        media_rules: rules,
    });
    host.selections.insert("body".into(), vec![body.0]);
    let checks: Vec<(&str, Value)> = options
        .into_iter()
        .map(|o| ("css-orientation-lock", o))
        .collect();
    run_rule("css-orientation-lock", &snap, &mut host, &checks)
}

#[test]
fn a_rotation_in_an_orientation_query_fails_with_the_matched_elements() {
    let r = run(
        1,
        0,
        vec![rule(
            "@media (orientation: landscape)",
            "body",
            "transform: rotate(90deg);",
        )],
        None,
    );
    assert_eq!(r["result"], "failed");
    assert_eq!(
        r["violations"][0]["all"][0]["related"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn the_selector_html_lists_no_related_nodes() {
    let r = run(
        1,
        0,
        vec![rule(
            "@media (orientation: portrait)",
            "html",
            "transform: rotate(90deg);",
        )],
        None,
    );
    assert_eq!(r["violations"][0]["all"][0]["related"], json!([]));
}

#[test]
fn rotations_outside_orientation_queries_or_nested_pass() {
    let other = rule(
        "@media (min-width: 10px)",
        "body",
        "transform: rotate(90deg);",
    );
    let nested = MediaStyleRule {
        context: vec![
            "@media screen".into(),
            "@media (orientation: landscape)".into(),
        ],
        ..rule("", "body", "transform: rotate(90deg);")
    };
    assert_eq!(run(1, 0, vec![other, nested], None)["result"], "passed");
}

#[test]
fn unreadable_or_missing_sheets_cannot_be_judged() {
    assert_eq!(run(0, 0, vec![], None)["result"], "cantTell");
    let lock = rule("@media (orientation: landscape)", "body", "rotate: 90deg;");
    assert_eq!(run(1, 1, vec![lock], None)["result"], "cantTell");
}

#[test]
fn the_threshold_is_configurable() {
    let r = |t: Value| {
        run(
            1,
            0,
            vec![rule(
                "@media (orientation: landscape)",
                "body",
                "transform: rotate(94deg);",
            )],
            Some(t),
        )
    };
    assert_eq!(r(json!({"degreeThreshold": 10}))["result"], "failed");
    assert_eq!(r(json!({"degreeThreshold": 3}))["result"], "passed");
}

#[test]
fn angles_and_the_lock_window() {
    assert_eq!(angle_degrees("0.25turn"), Some(90.0));
    assert_eq!(angle_degrees("100grad"), Some(90.0));
    assert!((angle_degrees("1.5708rad").unwrap() - 90.0).abs() < 0.01);
    assert_eq!(
        transform_rotations("translate(10px, 0) rotate(90deg)"),
        vec![90.0]
    );
    assert_eq!(transform_rotations("rotateX(90deg)"), Vec::<f64>::new());
    assert!((transform_rotations("matrix(0, 1, -1, 0, 0, 0)")[0] - 90.0).abs() < 1e-9);
    assert_eq!(rotate_property("z 90deg"), Some(90.0));
    assert_eq!(rotate_property("x 90deg"), None);
    assert!(
        locks_orientation(88.0, 2.0)
            && !locks_orientation(87.9, 2.0)
            && locks_orientation(92.5, 2.0)
    );
    assert!(
        locks_orientation(270.0, 10.0)
            && !locks_orientation(269.9, 10.0)
            && locks_orientation(280.0, 10.0)
    );
    assert!(locks_orientation(-92.0, 2.0) && !locks_orientation(-628.0, 2.0));
}
