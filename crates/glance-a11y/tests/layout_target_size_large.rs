//! target-size: a target at least ten times the minimum both ways passes as `large`, before
//! anything covering, overflowing or near it is weighed (docs/spec/rules-visual-target-size-1.md,
//! cases 101 and 102), over hand-built snapshots.

mod support;

use glance_a11y::host::Rect;
use serde_json::{Value, json};
use support::outcome::run_rule_in;
use support::replay::{rect, style};
use support::{ReplayHost, page};

/// A button `#a` with box `me` and, when `other` is set, a second button `#b` painted above
/// it; both checks' (result group, data) for `#a`.
fn run(
    fast: bool,
    me: Rect,
    other: Option<Rect>,
    checks: &[(&str, Value)],
) -> (String, Value, Value) {
    let (mut b, body) = page(Some("en"));
    let a = b.el(Some(body), "button", &[("id", "a")]);
    b.text(a, "a");
    let second = other.map(|_| b.el(Some(body), "button", &[("id", "b")]));
    if let Some(s) = second {
        b.text(s, "b");
    }
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(body.0, style(&[]));
    host.boxes.insert(body.0, rect(0.0, 0.0, 1280.0, 900.0));
    let abs = style(&[("display", "inline-block"), ("position", "absolute")]);
    let mut boxes = vec![(a.0, me)];
    if let (Some(s), Some(r)) = (second, other) {
        boxes.push((s.0, r));
    }
    for (n, r) in &boxes {
        host.styles.insert(*n, abs.clone());
        host.boxes.insert(*n, *r);
    }
    let mut paint = boxes.clone();
    paint.push((body.0, rect(0.0, 0.0, 1280.0, 900.0)));
    host.paint = Some(paint);
    let raw = run_rule_in(fast, "target-size", &snap, &mut host, checks);
    for group in ["passes", "violations", "incomplete"] {
        for node in raw[group].as_array().into_iter().flatten() {
            if node["target"] != json!(["#a"]) {
                continue;
            }
            let data = |id: &str| {
                node["any"]
                    .as_array()
                    .expect("any")
                    .iter()
                    .find(|c| c["id"] == id)
                    .map_or(Value::Null, |c| c["data"].clone())
            };
            return (group.into(), data("target-size"), data("target-offset"));
        }
    }
    panic!("#a not reported: {raw}");
}

fn large_size() -> Value {
    json!({"messageKey": "large", "minSize": 24.0})
}

fn large_offset() -> Value {
    json!({"messageKey": "large", "minOffset": 24.0})
}

#[test]
fn ten_times_the_minimum_both_ways_is_large() {
    let (group, size, offset) = run(false, rect(10.0, 10.0, 240.0, 240.0), None, &[]);
    assert_eq!(group, "passes");
    assert_eq!((size, offset), (large_size(), large_offset()));
}

#[test]
fn lengths_are_rounded_to_one_decimal_first() {
    // Chrome lays out in 64ths: 239.953125 rounds to 240.0, 239.9375 to 239.9 (observed).
    let (_, size, _) = run(false, rect(10.0, 10.0, 300.0, 239.953125), None, &[]);
    assert_eq!(size, large_size());
    let (_, size, _) = run(false, rect(10.0, 10.0, 300.0, 239.9375), None, &[]);
    assert_eq!(size["messageKey"], Value::Null, "{size}");
}

#[test]
fn just_under_either_way_is_measured_as_usual() {
    for r in [
        rect(10.0, 10.0, 239.5, 300.0),
        rect(10.0, 10.0, 300.0, 239.5),
    ] {
        let (_, size, offset) = run(false, r, None, &[]);
        assert_eq!(size["messageKey"], Value::Null, "{size}");
        assert_eq!(offset["messageKey"], Value::Null, "{offset}");
    }
}

#[test]
fn a_cover_or_a_close_neighbour_does_not_matter() {
    let covered = run(
        false,
        rect(10.0, 10.0, 300.0, 300.0),
        Some(rect(5.0, 5.0, 310.0, 310.0)),
        &[],
    );
    assert_eq!((covered.1, covered.2), (large_size(), large_offset()));
    let near = run(
        false,
        rect(10.0, 10.0, 300.0, 300.0),
        Some(rect(315.0, 10.0, 10.0, 10.0)),
        &[],
    );
    assert_eq!((near.1, near.2), (large_size(), large_offset()));
}

#[test]
fn each_check_scales_with_its_own_option() {
    let opts = [
        ("target-size", json!({"minSize": 30})),
        ("target-offset", json!({"minOffset": 24})),
    ];
    let (_, size, offset) = run(false, rect(10.0, 10.0, 299.0, 299.0), None, &opts);
    assert_eq!(
        size,
        json!({"minSize": 30.0, "width": 299.0, "height": 299.0})
    );
    assert_eq!(offset, large_offset());
}

#[test]
fn fast_mode_knows_large_without_hit_tests() {
    let (group, size, offset) = run(
        true,
        rect(10.0, 10.0, 300.0, 300.0),
        Some(rect(5.0, 5.0, 310.0, 310.0)),
        &[],
    );
    assert_eq!(group, "passes");
    assert_eq!((size, offset), (large_size(), large_offset()));
}
