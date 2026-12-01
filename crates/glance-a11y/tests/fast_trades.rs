//! The trades fast mode makes (conformance/fast/trades.json): each reports incomplete, never a
//! violation, where exact mode needs the analysis it skips.

mod support;

use glance_a11y::host::Rect;
use serde_json::Value;
use support::outcome::link::run_link_in;
use support::outcome::{nodes, run_rule_in};
use support::replay::{rect, style};
use support::{ReplayHost, page};

type Groups = Vec<(String, Vec<(String, Value)>)>;

/// Buttons with the given boxes, painted later-on-top when `paint`, else with every hit test an
/// error; the groups and how many hit tests were asked.
fn targets(fast: bool, paint: bool, boxes: &[Rect]) -> (Groups, usize) {
    let (mut b, body) = page(Some("en"));
    let ids: Vec<_> = boxes
        .iter()
        .map(|_| {
            let n = b.el(Some(body), "button", &[]);
            b.text(n, "b");
            n
        })
        .collect();
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(body.0, style(&[]));
    host.boxes.insert(body.0, rect(0.0, 0.0, 800.0, 600.0));
    let mut order = Vec::new();
    for (n, r) in ids.iter().zip(boxes).rev() {
        let s = style(&[("display", "inline-block"), ("position", "absolute")]);
        host.styles.insert(n.0, s);
        host.boxes.insert(n.0, *r);
        order.push((n.0, *r));
    }
    order.push((body.0, rect(0.0, 0.0, 800.0, 600.0)));
    host.paint = paint.then_some(order);
    let g = nodes(&run_rule_in(fast, "target-size", &snap, &mut host, &[]));
    (g, host.hit_calls)
}

fn groups(g: &Groups) -> Vec<&str> {
    g.iter().map(|(k, _)| k.as_str()).collect()
}

#[test]
fn fast_target_size_passes_a_large_lone_target_without_hit_tests() {
    let (g, hits) = targets(true, false, &[rect(10.0, 10.0, 30.0, 30.0)]);
    assert_eq!(groups(&g), ["passes"]);
    assert_eq!(hits, 0);
    let (exact, _) = targets(false, true, &[rect(10.0, 10.0, 30.0, 30.0)]);
    assert_eq!(g, exact);
}

#[test]
fn fast_target_size_passes_a_small_lone_target_on_spacing() {
    let (g, hits) = targets(true, false, &[rect(10.0, 10.0, 20.0, 20.0)]);
    assert_eq!(groups(&g), ["passes"]);
    assert_eq!(hits, 0);
    let offset = serde_json::json!({"closestOffset": 24.0, "minOffset": 24.0});
    assert_eq!(g[0].1, [("target-offset".to_string(), offset)]);
}

#[test]
fn fast_target_size_reports_close_small_targets_incomplete_where_exact_fails_them() {
    let boxes = [rect(10.0, 10.0, 20.0, 20.0), rect(32.0, 10.0, 20.0, 20.0)];
    assert_eq!(groups(&targets(false, true, &boxes).0), ["violations"; 2]);
    let (g, hits) = targets(true, false, &boxes);
    assert_eq!(groups(&g), ["incomplete"; 2]);
    assert_eq!(hits, 0);
}

#[test]
fn fast_target_size_reports_overlapping_targets_incomplete() {
    let boxes = [rect(10.0, 10.0, 40.0, 40.0), rect(30.0, 10.0, 40.0, 40.0)];
    assert!(groups(&targets(false, true, &boxes).0).contains(&"violations"));
    let (g, hits) = targets(true, false, &boxes);
    assert_eq!(groups(&g), ["incomplete"; 2]);
    assert_eq!(hits, 0);
}

#[test]
fn fast_target_size_passes_large_targets_well_apart() {
    let boxes = [rect(10.0, 10.0, 30.0, 30.0), rect(100.0, 10.0, 30.0, 30.0)];
    let (g, hits) = targets(true, false, &boxes);
    assert_eq!(groups(&g), ["passes"; 2]);
    assert_eq!(hits, 0);
}

const BEFORE: &str = "This is a paragraph of text with ";
const AFTER: &str = " and more words after it.";
const GREY: (&str, &str) = ("color", "rgb(51, 51, 51)");

#[test]
fn fast_link_in_text_block_reports_a_colour_only_link_incomplete_where_exact_fails_it() {
    let exact = run_link_in(false, BEFORE, AFTER, &[GREY], "none");
    assert_eq!(exact[0].0, "violations");
    let g = run_link_in(true, BEFORE, AFTER, &[GREY], "none");
    assert_eq!(g[0].0, "incomplete");
    assert_eq!(g[0].1[0], ("link-in-text-block".to_string(), Value::Null));
}

#[test]
fn fast_link_in_text_block_still_passes_a_link_with_a_style_cue() {
    let link = [GREY, ("text-decoration-line", "underline")];
    let g = run_link_in(true, BEFORE, AFTER, &link, "none");
    assert_eq!(g[0].0, "passes");
}

#[test]
fn fast_link_in_text_block_reports_a_contrasting_colour_only_link_incomplete() {
    let red = ("color", "rgb(255, 0, 0)");
    assert_eq!(
        run_link_in(false, BEFORE, AFTER, &[red], "none")[0].0,
        "passes"
    );
    let g = run_link_in(true, BEFORE, AFTER, &[red], "none");
    assert_eq!(g[0].0, "incomplete");
}
