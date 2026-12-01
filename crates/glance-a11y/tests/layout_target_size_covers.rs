//! target-size: elements that are not targets but are painted over one split it for the offset
//! check, as targets above it do (docs/spec/rules-visual-target-size-1.md, cases 103 to 105),
//! over hand-built snapshots. The size check ignores them.

mod support;

use glance_a11y::host::Rect;
use serde_json::{Value, json};
use support::outcome::run_rule;
use support::replay::{rect, style};
use support::{ReplayHost, page};

/// One element of a page (buttons are the targets): tag, id, index of its parent among the
/// earlier ones (`None`: the body), and box. Elements are painted in document order, later on
/// top.
type El<'a> = (&'a str, &'a str, Option<usize>, Rect);

/// The rule's raw result over `els`, with `checks` options.
fn run(els: &[El<'_>], checks: &[(&str, Value)]) -> Value {
    run_hit(els, checks, &[], &[])
}

/// `run`, with `extra` attributes on the elements with those ids, and the elements with the ids
/// in `unhit` left out of every hit test (as off screen).
fn run_hit(
    els: &[El<'_>],
    checks: &[(&str, Value)],
    extra: &[(&str, &str, &str)],
    unhit: &[&str],
) -> Value {
    let (mut b, body) = page(Some("en"));
    let mut ids = Vec::new();
    for (tag, id, parent, _) in els {
        let p = parent.map_or(body, |i| ids[i]);
        let mut attrs = vec![("id", *id)];
        attrs.extend(extra.iter().filter(|e| e.0 == *id).map(|e| (e.1, e.2)));
        ids.push(b.el(Some(p), tag, &attrs));
    }
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(body.0, style(&[]));
    host.boxes.insert(body.0, rect(0.0, 0.0, 1280.0, 900.0));
    let abs = style(&[("display", "block"), ("position", "absolute")]);
    let mut paint = Vec::new();
    for (n, (_, id, _, r)) in ids.iter().zip(els).rev() {
        host.styles.insert(n.0, abs.clone());
        host.boxes.insert(n.0, *r);
        if !unhit.contains(id) {
            paint.push((n.0, *r));
        }
    }
    paint.push((body.0, rect(0.0, 0.0, 1280.0, 900.0)));
    host.paint = Some(paint);
    run_rule("target-size", &snap, &mut host, checks)
}

/// `id`'s target-offset data and the ids of its related nodes; `Null` when it is not listed.
fn offset(raw: &Value, id: &str) -> (Value, Vec<Value>) {
    for group in ["passes", "violations", "incomplete"] {
        for node in raw[group].as_array().into_iter().flatten() {
            if node["target"] != json!([format!("#{id}")]) {
                continue;
            }
            let any = node["any"].as_array().expect("any");
            let Some(c) = any.iter().find(|c| c["id"] == "target-offset") else {
                return (Value::Null, vec![]);
            };
            let related = c["related"].as_array().expect("related");
            return (
                c["data"].clone(),
                related.iter().map(|r| r["target"][0].clone()).collect(),
            );
        }
    }
    panic!("#{id} not reported: {raw}");
}

fn big_min() -> Vec<(&'static str, Value)> {
    vec![("target-size", json!({"minSize": 1000}))]
}

fn passes_24() -> Value {
    json!({"closestOffset": 24.0, "minOffset": 24.0})
}

const BIG: El<'static> = (
    "button",
    "big",
    None,
    Rect {
        x: 10.0,
        y: 10.0,
        width: 60.0,
        height: 60.0,
    },
);
const W: Rect = Rect {
    x: 40.0,
    y: 12.0,
    width: 28.0,
    height: 28.0,
};

#[test]
fn a_box_painted_between_two_targets_splits_the_lower_one() {
    // An empty box over `big`, under `n` (p14 case 110).
    let els = [
        BIG,
        ("div", "w", None, W),
        ("button", "n", None, rect(44.0, 16.0, 20.0, 20.0)),
    ];
    assert_eq!(offset(&run(&els, &[]), "n").0, passes_24());
    let (data, related) = offset(&run(&els, &big_min()), "big");
    assert_eq!(data, json!({"closestOffset": 12.8, "minOffset": 24.0}));
    assert_eq!(related, [json!("#n")]);
}

#[test]
fn so_does_the_wrapper_of_a_target_on_top() {
    // `n` inside the box (p14 case 112): the box is `n`'s ancestor, yet still over `big`.
    let els = [
        BIG,
        ("div", "w", None, W),
        ("button", "n", Some(1), rect(44.0, 16.0, 20.0, 20.0)),
    ];
    assert_eq!(offset(&run(&els, &[]), "n").0, passes_24());
}

#[test]
fn the_pieces_it_leaves_are_measured_from() {
    // A box on `big` leaves a 2px strip whose centre is 11.7px from `m` (p14 case 113).
    let els = [
        BIG,
        ("div", "w", None, W),
        ("button", "m", None, rect(80.0, 16.0, 20.0, 20.0)),
    ];
    let (data, related) = offset(&run(&els, &big_min()), "big");
    assert_eq!(data, json!({"closestOffset": 23.4, "minOffset": 24.0}));
    assert_eq!(related, [json!("#m")]);
}

#[test]
fn a_box_under_the_target_does_not_split_it() {
    // The same box painted before `big`: nothing changes (`big` measured whole).
    let els = [
        ("div", "w", None, W),
        BIG,
        ("button", "m", None, rect(80.0, 16.0, 20.0, 20.0)),
    ];
    assert_eq!(offset(&run(&els, &big_min()), "big").0, passes_24());
}

#[test]
fn a_box_the_hit_test_cannot_see_does_not_split_it() {
    // Case 110 off screen: neither `big` nor the box is found, so the box is left out and `n`
    // is measured to the whole of `big` again.
    let els = [
        BIG,
        ("div", "w", None, W),
        ("button", "n", None, rect(44.0, 16.0, 20.0, 20.0)),
    ];
    let raw = run_hit(&els, &[], &[], &["big", "w"]);
    assert_eq!(
        offset(&raw, "n").0,
        json!({"closestOffset": 20.0, "minOffset": 24.0})
    );
}

/// `a` (20x20) holding a 10x30 child `c`, 2px left of `b` (p3 case 34, p4 case 53).
fn nested(tag: &str, attrs: &[(&str, &str, &str)]) -> (Value, Value) {
    let els = [
        ("button", "a", None, rect(10.0, 10.0, 20.0, 20.0)),
        (tag, "c", Some(0), rect(10.0, 10.0, 10.0, 30.0)),
        ("button", "b", None, rect(32.0, 10.0, 20.0, 20.0)),
    ];
    let raw = run_hit(&els, &[], attrs, &[]);
    (offset(&raw, "a").0, offset(&raw, "b").0)
}

#[test]
fn a_focusable_child_or_a_target_inside_splits_its_parent() {
    // Both are measured from and to what is left of `a`: its right half, centred 17px from b's.
    let ten = json!({"closestOffset": 10.0, "minOffset": 24.0});
    assert_eq!(
        nested("i", &[("c", "tabindex", "0")]),
        (ten.clone(), ten.clone())
    );
    assert_eq!(nested("button", &[]), (ten.clone(), ten));
}

#[test]
fn a_child_that_cannot_take_focus_does_not() {
    let twenty = json!({"closestOffset": 20.0, "minOffset": 24.0});
    assert_eq!(nested("i", &[]).1, twenty);
}
