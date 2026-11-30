//! link-in-text-block over hand-built snapshots (docs/spec/rules-visual-link-in-text-block.md).

mod support;

use serde_json::{Value, json};
use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

type Groups = Vec<(String, Vec<(String, Value)>)>;

/// `<p>` holding `before`, an inline link styled `link`, then `after`.
fn run_in(before: &str, after: &str, link: &[(&str, &str)]) -> Groups {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    b.text(p, before);
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "a link");
    b.text(p, after);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(
        a.0,
        style(&[[("display", "inline")].as_slice(), link].concat()),
    );
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    host.paint = Some(vec![
        (a.0, rect(100.0, 8.0, 40.0, 18.0)),
        (p.0, rect(8.0, 8.0, 600.0, 18.0)),
    ]);
    nodes(&run_rule("link-in-text-block", &snap, &mut host, &[]))
}

fn run(before: &str, link: &[(&str, &str)]) -> Groups {
    run_in(before, " and more words after it.", link)
}

const BEFORE: &str = "This is a paragraph of text with ";

#[test]
fn a_dark_grey_link_in_black_text_fails_on_colour_and_style() {
    let g = run(BEFORE, &[("color", "rgb(51, 51, 51)")]);
    assert_eq!(g[0].0, "violations");
    let want = json!({"messageKey": "fgContrast", "contrastRatio": 1.66, "requiredContrastRatio": 3,
        "nodeColor": "#333333", "parentColor": "#000000"});
    assert_eq!(g[0].1[0], ("link-in-text-block".to_string(), want));
    assert_eq!(
        g[0].1[1],
        ("link-in-text-block-style".to_string(), Value::Null)
    );
}

#[test]
fn an_underline_or_a_visible_bottom_border_passes() {
    let grey = ("color", "rgb(51, 51, 51)");
    assert_eq!(
        run(BEFORE, &[grey, ("text-decoration-line", "underline")])[0].0,
        "passes"
    );
    assert_eq!(
        run(BEFORE, &[grey, ("border-bottom-width", "1px")])[0].0,
        "passes"
    );
    let clear = [
        grey,
        ("border-bottom-width", "1px"),
        ("border-bottom-color", "rgba(0, 0, 0, 0)"),
    ];
    assert_eq!(run(BEFORE, &clear)[0].0, "violations");
}

#[test]
fn a_background_with_contrast_passes_a_link_whose_colour_lacks_it() {
    let g = run(
        BEFORE,
        &[
            ("color", "rgb(51, 51, 51)"),
            ("background-color", "rgb(0, 0, 0)"),
        ],
    );
    assert_eq!(g[0].0, "passes");
}

#[test]
fn a_link_with_no_more_text_around_it_than_its_own_is_not_tested() {
    assert!(run_in("Hi ", "", &[("color", "rgb(51, 51, 51)")]).is_empty());
    assert_eq!(
        run_in("Hi there ", "", &[("color", "rgb(51, 51, 51)")]).len(),
        1
    );
}

/// `<p>` with a red link, then a `<div>` styled `overlay` whose box is `over`.
fn run_overlaid(overlay: &[(&str, &str)], over: (f64, f64, f64, f64)) -> Groups {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    b.text(p, BEFORE);
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "a link");
    b.text(p, " and more words after it.");
    let d = b.el(Some(body), "div", &[]);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let link = [("display", "inline"), ("color", "rgb(238, 0, 0)")];
    host.styles.insert(a.0, style(&link));
    host.styles.insert(d.0, style(overlay));
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    host.boxes.insert(d.0, rect(over.0, over.1, over.2, over.3));
    // The hit test sees the link on top, as it does under a `pointer-events: none` overlay.
    host.paint = Some(vec![
        (a.0, rect(100.0, 8.0, 40.0, 18.0)),
        (p.0, rect(8.0, 8.0, 600.0, 18.0)),
    ]);
    nodes(&run_rule("link-in-text-block", &snap, &mut host, &[]))
}

#[test]
fn a_positioned_box_over_the_link_centre_makes_it_incomplete() {
    let g = run_overlaid(&[("position", "absolute")], (0.0, 0.0, 600.0, 200.0));
    assert_eq!(g[0].0, "incomplete");
    assert_eq!(g[0].1[0].1, json!({"messageKey": "bgOverlap"}));
    let corner = run_overlaid(&[("position", "absolute")], (0.0, 0.0, 110.0, 20.0));
    assert_eq!(corner[0].0, "passes");
    let in_flow = run_overlaid(&[], (0.0, 0.0, 600.0, 200.0));
    assert_eq!(in_flow[0].0, "passes");
}

#[test]
fn text_between_links_counts_only_when_it_outweighs_the_links() {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "A");
    b.text(p, " - see also - ");
    let a2 = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a2, "a much longer second link");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    for n in [a, a2] {
        host.styles.insert(n.0, style(&[("display", "inline")]));
        host.boxes.insert(n.0, rect(100.0, 8.0, 40.0, 18.0));
    }
    assert!(nodes(&run_rule("link-in-text-block", &snap, &mut host, &[])).is_empty());
}

#[test]
fn a_link_inside_a_button_is_not_tested() {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    let button = b.el(Some(p), "button", &[]);
    b.text(button, BEFORE);
    let a = b.el(Some(button), "a", &[("href", "#")]);
    b.text(a, "a link");
    b.text(button, " and more words after it.");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(
        a.0,
        style(&[("display", "inline"), ("color", "rgb(51, 51, 51)")]),
    );
    host.styles
        .insert(button.0, style(&[("display", "inline-block")]));
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    assert!(nodes(&run_rule("link-in-text-block", &snap, &mut host, &[])).is_empty());
}

#[test]
fn hidden_text_counts_inside_a_link_but_not_outside_it() {
    // "some words " (10 collapsed) around a link reading "ab" plus 12 hidden characters.
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    b.text(p, "some words ");
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "ab");
    let hidden = b.el(Some(a), "span", &[]);
    b.text(hidden, "hidden words");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(a.0, style(&[("display", "inline")]));
    host.styles.insert(hidden.0, style(&[("display", "none")]));
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    assert!(nodes(&run_rule("link-in-text-block", &snap, &mut host, &[])).is_empty());
}

#[test]
fn a_buttons_text_weighs_with_the_links() {
    let run_with = |around: &str| {
        let (mut b, body) = page(Some("en"));
        let p = b.el(Some(body), "p", &[]);
        b.text(p, around);
        let a = b.el(Some(p), "a", &[("href", "#")]);
        b.text(a, "the link");
        let button = b.el(Some(p), "button", &[]);
        b.text(button, "x");
        let snap = b.build();
        let mut host = ReplayHost::new().with_default_style();
        host.styles.insert(a.0, style(&[("display", "inline")]));
        host.styles
            .insert(button.0, style(&[("display", "inline-block")]));
        host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
        nodes(&run_rule("link-in-text-block", &snap, &mut host, &[])).len()
    };
    assert_eq!(run_with("abcdefghi "), 0, "9 around, 8 + 1 in widgets");
    assert_eq!(run_with("abcdefghij "), 1, "10 around");
}

#[test]
fn a_block_child_cuts_the_text_into_runs() {
    let (mut b, body) = page(Some("en"));
    let outer = b.el(Some(body), "div", &[]);
    b.text(outer, "some words before it all");
    let inner = b.el(Some(outer), "div", &[]);
    b.text(inner, "x");
    let a = b.el(Some(outer), "a", &[("href", "#")]);
    b.text(a, "the link");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(a.0, style(&[("display", "inline")]));
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    assert!(nodes(&run_rule("link-in-text-block", &snap, &mut host, &[])).is_empty());
}
