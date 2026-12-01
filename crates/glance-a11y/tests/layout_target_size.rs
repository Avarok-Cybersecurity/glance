//! target-size over hand-built snapshots (docs/spec/rules-visual-target-size-1.md).

mod support;

use glance_a11y::host::Rect;
use serde_json::{Value, json};
use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

type Groups = Vec<(String, Vec<(String, Value)>)>;

/// Buttons with the given attributes and boxes, painted later-on-top.
fn run(buttons: &[(&[(&str, &str)], Rect)]) -> Groups {
    run_with(buttons, &[])
}

fn run_with(buttons: &[(&[(&str, &str)], Rect)], checks: &[(&str, Value)]) -> Groups {
    nodes(&run_raw(buttons, checks))
}

/// The rule's raw result for `run_with`'s page.
fn run_raw(buttons: &[(&[(&str, &str)], Rect)], checks: &[(&str, Value)]) -> Value {
    let (mut b, body) = page(Some("en"));
    let ids: Vec<_> = buttons
        .iter()
        .map(|(attrs, _)| {
            let n = b.el(Some(body), "button", attrs);
            b.text(n, "b");
            n
        })
        .collect();
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(body.0, style(&[]));
    host.boxes.insert(body.0, rect(0.0, 0.0, 800.0, 600.0));
    let mut paint = Vec::new();
    for (n, (_, r)) in ids.iter().zip(buttons).rev() {
        host.styles.insert(
            n.0,
            style(&[("display", "inline-block"), ("position", "absolute")]),
        );
        host.boxes.insert(n.0, *r);
        paint.push((n.0, *r));
    }
    paint.push((body.0, rect(0.0, 0.0, 800.0, 600.0)));
    host.paint = Some(paint);
    run_rule("target-size", &snap, &mut host, checks)
}

fn data(g: &Groups, group: &str, check: &str) -> Vec<Value> {
    g.iter()
        .filter(|(k, _)| k == group)
        .flat_map(|(_, c)| {
            c.iter()
                .filter(|(id, _)| id == check)
                .map(|(_, d)| d.clone())
        })
        .collect()
}

#[test]
fn a_24px_target_passes_and_a_lone_small_one_passes_on_spacing() {
    let g = run(&[(&[], rect(10.0, 10.0, 24.0, 24.0))]);
    assert_eq!(
        data(&g, "passes", "target-size"),
        [json!({"minSize": 24.0, "width": 24.0, "height": 24.0})]
    );
    let g = run(&[(&[], rect(10.0, 10.0, 20.0, 20.0))]);
    assert_eq!(
        data(&g, "passes", "target-offset"),
        [json!({"closestOffset": 24.0, "minOffset": 24.0})]
    );
}

#[test]
fn small_targets_with_centres_22px_apart_fail_with_offset_20() {
    let g = run(&[
        (&[], rect(10.0, 10.0, 20.0, 20.0)),
        (&[], rect(32.0, 10.0, 20.0, 20.0)),
    ]);
    let off = data(&g, "violations", "target-offset");
    let want = json!({"closestOffset": 20.0, "minOffset": 24.0});
    assert_eq!(off, [want.clone(), want]);
}

#[test]
fn a_target_on_top_shrinks_the_one_below() {
    let g = run(&[
        (&[], rect(10.0, 10.0, 40.0, 40.0)),
        (&[], rect(30.0, 30.0, 40.0, 40.0)),
    ]);
    let size = data(&g, "violations", "target-size");
    let want =
        json!({"messageKey": "partiallyObscured", "minSize": 24.0, "width": 20.0, "height": 40.0});
    assert_eq!(size, [want]);
}

#[test]
fn a_failing_target_outside_the_tab_order_is_for_review() {
    let g = run(&[
        (&[("tabindex", "-1")], rect(10.0, 10.0, 10.0, 10.0)),
        (&[], rect(22.0, 0.0, 40.0, 40.0)),
    ]);
    assert_eq!(data(&g, "incomplete", "target-size").len(), 1);
    assert_eq!(
        data(&g, "incomplete", "target-offset"),
        [json!({"closestOffset": 14.0, "minOffset": 24.0})]
    );
}

#[test]
fn a_target_under_another_measures_from_its_closest_free_strip() {
    // 60x60 under an 8x8 at its bottom-right: the 4px strip to the right of the small one is
    // where the offset is taken from (19.6px to its centre, so 2 x 7.6).
    let g = run_with(
        &[
            (&[], rect(10.0, 10.0, 60.0, 60.0)),
            (&[], rect(58.0, 58.0, 8.0, 8.0)),
        ],
        &[("target-size", json!({"minSize": 70}))],
    );
    let off = data(&g, "violations", "target-offset");
    assert_eq!(off[0], json!({"closestOffset": 21.6, "minOffset": 24.0}));
}

#[test]
fn composite_roles_but_listbox_and_combobox_and_tabpanels_are_not_targets() {
    for (r, target) in [
        ("tablist", false),
        ("grid", false),
        ("radiogroup", false),
        ("tabpanel", false),
        ("listbox", true),
        ("combobox", true),
        ("tab", true),
    ] {
        let g = run(&[(&[("role", r)], rect(10.0, 10.0, 30.0, 30.0))]);
        assert_eq!(!g.is_empty(), target, "{r}: {g:?}");
    }
}

#[test]
fn a_wholly_covered_target_relates_every_cover_in_document_order() {
    let r = run_raw(
        &[
            (&[], rect(10.0, 10.0, 10.0, 10.0)),
            (&[], rect(8.0, 8.0, 14.0, 14.0)),
            (&[], rect(6.0, 6.0, 18.0, 18.0)),
        ],
        &[],
    );
    let first = r["passes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["any"][0]["data"] == json!({"messageKey": "obscured"}))
        .unwrap();
    let related: Vec<&Value> = first["any"][0]["related"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| &r["target"][0])
        .collect();
    assert_eq!(
        related,
        [&json!("button:nth-child(2)"), &json!("button:nth-child(3)")],
        "{first}"
    );
}
