//! target-size: content overflowing a target (docs/spec/rules-visual-target-size-2.md, cases 97
//! to 100), over hand-built snapshots.

mod support;

use glance_a11y::host::Rect;
use serde_json::{Value, json};
use support::outcome::run_rule;
use support::replay::{rect, style};
use support::{ReplayHost, page};

/// Two 20x20 buttons 2px apart, the first holding a child with box `child`.
fn run(child: Rect) -> Value {
    let (mut b, body) = page(Some("en"));
    let first = b.el(Some(body), "button", &[("id", "a")]);
    let inner = b.el(Some(first), "i", &[("id", "c")]);
    let second = b.el(Some(body), "button", &[("id", "b")]);
    b.text(second, "b");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(body.0, style(&[]));
    host.boxes.insert(body.0, rect(0.0, 0.0, 800.0, 600.0));
    let abs = style(&[("display", "inline-block"), ("position", "absolute")]);
    let boxes = [
        (second, rect(32.0, 10.0, 20.0, 20.0)),
        (inner, child),
        (first, rect(10.0, 10.0, 20.0, 20.0)),
    ];
    for (n, r) in boxes {
        host.styles.insert(
            n.0,
            if n == inner {
                style(&[("display", "block")])
            } else {
                abs.clone()
            },
        );
        host.boxes.insert(n.0, r);
    }
    let mut paint: Vec<_> = boxes.iter().map(|(n, r)| (n.0, *r)).collect();
    paint.push((body.0, rect(0.0, 0.0, 800.0, 600.0)));
    host.paint = Some(paint);
    run_rule("target-size", &snap, &mut host, &[])
}

/// The first button's group and its target-size check (data, related targets).
fn first(raw: &Value) -> (String, Value, Vec<Value>) {
    for group in ["violations", "passes", "incomplete"] {
        for node in raw[group].as_array().into_iter().flatten() {
            if node["target"] != json!(["#a"]) {
                continue;
            }
            let checks = node["any"].as_array().expect("any");
            let check = checks
                .iter()
                .find(|c| c["id"] == "target-size")
                .expect("target-size");
            let related = check["related"].as_array().expect("related");
            let related = related.iter().map(|r| r["target"].clone()).collect();
            return (group.into(), check["data"].clone(), related);
        }
    }
    panic!("#a not reported: {raw}");
}

#[test]
fn a_child_one_pixel_past_a_small_target_makes_it_undecidable() {
    let (group, data, related) = first(&run(rect(10.0, 10.0, 10.0, 21.0)));
    assert_eq!(group, "incomplete");
    assert_eq!(
        data,
        json!({"minSize": 24.0, "messageKey": "contentOverflow"})
    );
    assert_eq!(related, [json!(["#c"])]);
}

#[test]
fn a_child_inside_the_target_leaves_it_a_violation() {
    let (group, data, _) = first(&run(rect(10.0, 10.0, 10.0, 20.0)));
    assert_eq!(group, "violations");
    assert_eq!(
        data,
        json!({"minSize": 24.0, "width": 20.0, "height": 20.0})
    );
}

#[test]
fn a_child_in_another_200px_cell_does_not_count() {
    let (group, _, _) = first(&run(rect(10.0, 200.0, 10.0, 10.0)));
    assert_eq!(group, "violations");
}
