//! target-size: pairs of targets that ignore each other (docs/spec/rules-visual-target-size-1.md,
//! "Pairs that do not count"): a widget that is all of another's content, and links to one place.

mod support;

use glance_a11y::generated::snapshot_columns::NS_SVG;
use serde_json::{Value, json};
use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

type Groups = Vec<(String, Vec<(String, Value)>)>;

/// A `w`-px square link at (10, 10) holding a 10px button at its corner, then, when `extra`
/// is set, an empty `<span>` (a second child).
fn link_with_button(w: f64, extra: bool) -> Groups {
    let (mut b, body) = page(Some("en"));
    let a = b.el(Some(body), "a", &[("href", "/x")]);
    let button = b.el(Some(a), "button", &[]);
    let span = extra.then(|| b.el(Some(a), "span", &[]));
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.boxes.insert(body.0, rect(0.0, 0.0, 800.0, 600.0));
    let abs = style(&[("display", "block"), ("position", "absolute")]);
    host.styles.insert(a.0, abs.clone());
    host.styles.insert(button.0, style(&[("display", "block")]));
    host.boxes.insert(a.0, rect(10.0, 10.0, w, w));
    host.link_urls.insert(a.0, "http://h/x".to_string());
    host.boxes.insert(button.0, rect(10.0, 10.0, 10.0, 10.0));
    if let Some(s) = span {
        host.boxes.insert(s.0, rect(10.0, 20.0, 0.0, 0.0));
    }
    host.paint = Some(vec![
        (button.0, rect(10.0, 10.0, 10.0, 10.0)),
        (a.0, rect(10.0, 10.0, w, w)),
        (body.0, rect(0.0, 0.0, 800.0, 600.0)),
    ]);
    nodes(&run_rule("target-size", &snap, &mut host, &[]))
}

fn group_of(g: &Groups, i: usize) -> (&str, &[(String, Value)]) {
    (g[i].0.as_str(), g[i].1.as_slice())
}

#[test]
fn a_widget_that_is_not_the_only_content_obscures_and_crowds_its_target() {
    let g = link_with_button(30.0, true);
    let (outcome, checks) = group_of(&g, 0);
    assert_eq!(outcome, "violations", "{g:?}");
    let want = json!({"messageKey": "partiallyObscured", "minSize": 24.0, "width": 30.0,
        "height": 20.0});
    assert_eq!(checks[0], ("target-size".to_string(), want));
}

#[test]
fn a_widget_that_is_the_only_content_is_ignored_unless_it_covers_all() {
    let g = link_with_button(30.0, false);
    assert!(g.iter().all(|(k, _)| k == "passes"), "{g:?}");
    let g = link_with_button(10.0, false);
    let (outcome, checks) = group_of(&g, 0);
    assert_eq!(outcome, "passes");
    let obscured = ("target-size".to_string(), json!({"messageKey": "obscured"}));
    assert!(checks.contains(&obscured), "{checks:?}");
}

/// Two 10px links 2px apart (or overlapping by 5px when `overlap`), with these `href`s and
/// resolved URLs. Returns the first link's outcome and its target-offset data.
fn two_links(hrefs: [(&str, &str); 2], overlap: bool) -> (String, Value) {
    let (mut b, body) = page(Some("en"));
    let links: Vec<_> = hrefs
        .iter()
        .map(|(raw, _)| b.el(Some(body), "a", &[("href", raw)]))
        .collect();
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.boxes.insert(body.0, rect(0.0, 0.0, 800.0, 600.0));
    let step = if overlap { 5.0 } else { 12.0 };
    let mut paint = Vec::new();
    for (k, (a, (_, url))) in links.iter().zip(hrefs).enumerate() {
        let r = rect(10.0 + step * k as f64, 10.0, 10.0, 10.0);
        host.styles.insert(
            a.0,
            style(&[("display", "block"), ("position", "absolute")]),
        );
        host.boxes.insert(a.0, r);
        host.link_urls.insert(a.0, url.to_string());
        paint.insert(0, (a.0, r));
    }
    paint.push((body.0, rect(0.0, 0.0, 800.0, 600.0)));
    host.paint = Some(paint);
    let g = nodes(&run_rule("target-size", &snap, &mut host, &[]));
    let first = &g[0];
    let offset = first
        .1
        .iter()
        .find(|(id, _)| id == "target-offset")
        .unwrap();
    (first.0.clone(), offset.1.clone())
}

const U: &str = "http://h/x";

#[test]
fn links_to_one_destination_are_not_neighbours() {
    let (outcome, d) = two_links([("/x", U), ("./x", U)], false);
    assert_eq!(outcome, "passes");
    assert_eq!(d, json!({"closestOffset": 24.0, "minOffset": 24.0}));
    let (outcome, _) = two_links([("/x", U), ("/y", "http://h/y")], false);
    assert_eq!(
        outcome, "violations",
        "a different destination is a neighbour"
    );
}

#[test]
fn links_to_one_destination_do_not_obscure_each_other() {
    let (outcome, _) = two_links([("/x", U), ("/x", U)], true);
    assert_eq!(outcome, "passes");
}

#[test]
fn empty_bare_fragment_and_script_links_have_no_destination() {
    for raw in ["", "  ", "#", "/p#", " JavaScript:void(0)"] {
        let (outcome, _) = two_links([(raw, U), (raw, U)], false);
        assert_eq!(outcome, "violations", "{raw:?}");
    }
    let (outcome, _) = two_links([("#a", U), ("#a", U)], false);
    assert_eq!(outcome, "passes", "a named fragment is a destination");
}

#[test]
fn nothing_inside_an_svg_is_a_target() {
    let (mut b, body) = page(Some("en"));
    let svg = b.el(Some(body), "svg", &[("role", "button"), ("tabindex", "0")]);
    b.ns(svg, NS_SVG);
    let fo = b.el(Some(svg), "foreignObject", &[]);
    b.ns(fo, NS_SVG);
    let button = b.el(Some(fo), "button", &[]);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.boxes.insert(svg.0, rect(10.0, 10.0, 30.0, 30.0));
    host.boxes.insert(button.0, rect(10.0, 10.0, 30.0, 30.0));
    host.paint = Some(vec![(button.0, rect(10.0, 10.0, 30.0, 30.0))]);
    let g = nodes(&run_rule("target-size", &snap, &mut host, &[]));
    assert!(g.is_empty(), "{g:?}");
}

/// A link wrapped over two lines (bounding box 85x39 at (8, 10)) and a 52x17 block link at
/// (55, 32), inside the bounding box's lower right but `gap` px below the first line.
fn wrapped_link_and_block(gap: f64) -> Groups {
    let (mut b, body) = page(Some("en"));
    let a = b.el(Some(body), "a", &[("href", "/a")]);
    let n = b.el(Some(body), "a", &[("href", "/n")]);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.boxes.insert(body.0, rect(0.0, 0.0, 800.0, 600.0));
    host.styles.insert(a.0, style(&[("display", "inline")]));
    host.styles.insert(
        n.0,
        style(&[("display", "block"), ("position", "absolute")]),
    );
    let top = 10.0 + 17.0 + gap;
    host.boxes.insert(a.0, rect(8.0, 10.0, 85.0, 39.0));
    host.rects.insert(
        a.0,
        vec![rect(8.0, 10.0, 85.0, 17.0), rect(8.0, 32.0, 43.0, 17.0)],
    );
    host.boxes.insert(n.0, rect(55.0, top, 52.0, 17.0));
    host.link_urls.insert(a.0, "http://h/a".to_string());
    host.link_urls.insert(n.0, "http://h/n".to_string());
    host.paint = Some(vec![
        (n.0, rect(55.0, top, 52.0, 17.0)),
        (a.0, rect(8.0, 10.0, 85.0, 17.0)),
        (a.0, rect(8.0, 32.0, 43.0, 17.0)),
        (body.0, rect(0.0, 0.0, 800.0, 600.0)),
    ]);
    nodes(&run_rule("target-size", &snap, &mut host, &[]))
}

#[test]
fn a_wrapped_inline_neighbour_is_measured_to_its_lines() {
    // The wrapped link passes target-size (85x39 less the overlap); the block one does not.
    let offset = |g: &Groups| {
        let size_ok = |c: &[(String, Value)]| {
            c.iter()
                .any(|(id, d)| id == "target-size" && d["width"] != json!(52.0))
        };
        let (_, checks) = g.iter().find(|(_, c)| !size_ok(c)).unwrap();
        let o = checks.iter().find(|(id, _)| id == "target-offset").unwrap();
        o.1["closestOffset"].clone()
    };
    assert_eq!(
        offset(&wrapped_link_and_block(5.0)),
        json!(24.0),
        "13.5px below the first line"
    );
    assert_eq!(
        offset(&wrapped_link_and_block(0.0)),
        json!(17.0),
        "8.5px below it"
    );
}

#[test]
fn a_wrapped_inline_target_measures_from_its_lines() {
    // The block sits in the wrapped link's box but beside its second line, so the link's own
    // offset is taken from its line pieces, not from pieces of the whole box.
    let g = wrapped_link_and_block(5.0);
    // From the box, the top strip's centre is 11.9px from the block (23.8 < 24).
    let (_, link) = g.iter().find(|(_, c)| c.len() == 2).unwrap();
    assert_eq!(
        link[1],
        (
            "target-offset".to_string(),
            json!({"closestOffset": 24.0, "minOffset": 24.0})
        )
    );
}
