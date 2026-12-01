//! scrollable-region-focusable over hand-built snapshots (docs/spec/rules-visual-layout.md).

mod support;

use glance_a11y::host::ScrollBox;
use serde_json::Value;
use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

/// A 50px-high `overflow: auto` div holding `inner` (tag, attrs) then a text run at y `text_y`;
/// scroll height `scroll_h`.
fn run(
    div_attrs: &[(&str, &str)],
    inner: Option<(&str, &[(&str, &str)])>,
    text_y: f64,
    scroll_h: f64,
) -> Vec<(String, Vec<(String, Value)>)> {
    let (mut b, body) = page(Some("en"));
    let div = b.el(Some(body), "div", div_attrs);
    let child = inner.map(|(tag, attrs)| b.el(Some(div), tag, attrs));
    let p = b.el(Some(div), "p", &[]);
    let t = b.text(p, "Text");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(
        div.0,
        style(&[("overflow-x", "auto"), ("overflow-y", "auto")]),
    );
    host.boxes.insert(div.0, rect(8.0, 8.0, 300.0, 50.0));
    host.scrolls.insert(
        div.0,
        ScrollBox {
            client_width: 300.0,
            client_height: 50.0,
            scroll_width: 300.0,
            scroll_height: scroll_h,
            scroll_left: 0.0,
            scroll_top: 0.0,
        },
    );
    host.rects.insert(t.0, vec![rect(8.0, text_y, 30.0, 18.0)]);
    if let Some(c) = child {
        host.boxes.insert(c.0, rect(8.0, 8.0, 20.0, 20.0));
    }
    nodes(&run_rule(
        "scrollable-region-focusable",
        &snap,
        &mut host,
        &[],
    ))
}

fn ids(n: &[(String, Value)]) -> Vec<&str> {
    n.iter().map(|(id, _)| id.as_str()).collect()
}

#[test]
fn a_region_with_nothing_in_the_tab_order_fails_both_checks() {
    let n = run(&[], None, 200.0, 220.0);
    assert_eq!(n[0].0, "violations");
    assert_eq!(ids(&n[0].1), ["focusable-content", "focusable-element"]);
}

#[test]
fn a_focusable_region_or_content_passes() {
    assert_eq!(
        ids(&run(&[("tabindex", "0")], None, 200.0, 220.0)[0].1),
        ["focusable-element"]
    );
    let link = run(&[], Some(("a", &[("href", "#")])), 200.0, 220.0);
    assert_eq!(
        (link[0].0.as_str(), ids(&link[0].1)),
        ("passes", vec!["focusable-content"])
    );
}

#[test]
fn negative_tabindex_content_cannot_be_judged() {
    let n = run(&[], Some(("span", &[("tabindex", "-1")])), 200.0, 220.0);
    assert_eq!(n[0].0, "incomplete");
}

#[test]
fn small_overflow_and_content_in_view_are_not_tested() {
    assert!(run(&[], None, 50.0, 63.0).is_empty(), "13px of overflow");
    assert!(
        run(&[], None, 10.0, 220.0).is_empty(),
        "text wholly in view"
    );
    assert_eq!(
        run(&[], None, 50.0, 64.0).len(),
        1,
        "14px of overflow, text cut"
    );
}

#[test]
fn a_media_elements_children_are_never_asked_for_a_style() {
    let (mut b, body) = page(Some("en"));
    let video = b.el(Some(body), "video", &[("controls", "")]);
    let track = b.el(Some(video), "track", &[]);
    let snap = b.build();
    let mut host = ReplayHost::new();
    for n in snap.nodes().filter(|&n| snap.is_element(n) && n != track) {
        host.styles.insert(n.0, style(&[]));
    }
    let out = run_rule("scrollable-region-focusable", &snap, &mut host, &[]);
    assert!(
        nodes(&out).is_empty(),
        "the rule is inapplicable, not errored"
    );
}

/// A 50px-high scroller whose own text run is in view, followed by a child div with the given
/// style and box (the overflow); scroll height 220.
fn own_text_then(child: &[(&str, &str)], child_box: (f64, f64)) -> usize {
    let (mut b, body) = page(Some("en"));
    let div = b.el(Some(body), "div", &[]);
    let t = b.text(div, "Text");
    let filler = b.el(Some(div), "div", &[]);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let scroller = [("overflow-x", "auto"), ("overflow-y", "auto")];
    host.styles.insert(div.0, style(&scroller));
    host.styles.insert(filler.0, style(child));
    host.boxes.insert(div.0, rect(8.0, 8.0, 300.0, 50.0));
    host.boxes
        .insert(filler.0, rect(8.0, child_box.0, 300.0, child_box.1));
    host.rects.insert(t.0, vec![rect(8.0, 8.0, 30.0, 18.0)]);
    host.scrolls.insert(
        div.0,
        ScrollBox {
            client_width: 300.0,
            client_height: 50.0,
            scroll_width: 300.0,
            scroll_height: 220.0,
            scroll_left: 0.0,
            scroll_top: 0.0,
        },
    );
    let r = run_rule("scrollable-region-focusable", &snap, &mut host, &[]);
    nodes(&r).len()
}

/// srf-empty-filler: beside text of its own, an element that leaves the box makes the
/// region scrollable content even when it is empty; one with no box
/// of its own (`display: none` or `contents`) does not.
#[test]
fn an_empty_child_beside_own_text_that_leaves_the_box_applies() {
    assert_eq!(own_text_then(&[], (26.0, 200.0)), 1);
    assert_eq!(own_text_then(&[("visibility", "hidden")], (26.0, 200.0)), 1);
    assert_eq!(own_text_then(&[("display", "none")], (0.0, 0.0)), 0);
    assert_eq!(own_text_then(&[("display", "contents")], (0.0, 0.0)), 0);
    assert_eq!(own_text_then(&[], (26.0, 20.0)), 0, "a child in view");
}
