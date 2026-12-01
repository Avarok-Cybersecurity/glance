//! link-in-text-block: what cuts the text around a link into runs, and what text counts
//! (docs/spec/rules-visual-link-in-text-block.md, #lt-br, #lt-opacity).

mod support;

use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

/// `<p>` holding a `<span>` styled `span` with text, then `between` (a `<br>` when set), then
/// a link: the number of nodes the rule reports.
fn tested(span: &[(&str, &str)], br: bool) -> usize {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    let s = b.el(Some(p), "span", &[]);
    b.text(s, "some words before it all");
    let br = br.then(|| b.el(Some(p), "br", &[]));
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "the link");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.pseudo_style = Some(style(&[("content", "none")]));
    host.styles.insert(
        s.0,
        style(&[[("display", "inline")].as_slice(), span].concat()),
    );
    host.styles.insert(a.0, style(&[("display", "inline")]));
    if let Some(br) = br {
        // Chrome computes `display: inline` for `<br>`.
        host.styles.insert(br.0, style(&[("display", "inline")]));
    }
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    host.paint = Some(vec![(a.0, rect(100.0, 8.0, 40.0, 18.0))]);
    nodes(&run_rule("link-in-text-block", &snap, &mut host, &[])).len()
}

#[test]
fn a_line_break_cuts_the_text_into_runs() {
    assert_eq!(tested(&[], false), 1);
    assert_eq!(tested(&[], true), 0);
}

#[test]
fn transparent_text_does_not_count() {
    assert_eq!(tested(&[("opacity", "0")], false), 0);
    assert_eq!(tested(&[("opacity", "0.5")], false), 1);
}

/// `<p>abc<span>{space}</span>def <a>abcdef</a></p>` with the span styled `span`: the number
/// of nodes the rule reports. Six characters of link against `abc def` (7) or `abcdef` (6).
fn tested_around_space(space: &str, span: &[(&str, &str)]) -> usize {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    b.text(p, "abc");
    let s = b.el(Some(p), "span", &[]);
    b.text(s, space);
    b.text(p, "def ");
    let a = b.el(Some(p), "a", &[("href", "#")]);
    b.text(a, "abcdef");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.pseudo_style = Some(style(&[("content", "none")]));
    host.styles.insert(
        s.0,
        style(&[span, [("display", "inline")].as_slice()].concat()),
    );
    host.styles.insert(a.0, style(&[("display", "inline")]));
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    host.paint = Some(vec![(a.0, rect(100.0, 8.0, 40.0, 18.0))]);
    nodes(&run_rule("link-in-text-block", &snap, &mut host, &[])).len()
}

#[test]
fn white_space_alone_in_an_element_still_separates_words() {
    assert_eq!(tested_around_space(" ", &[]), 1);
    assert_eq!(tested_around_space("\u{a0}", &[]), 1);
    assert_eq!(tested_around_space("", &[]), 0);
    // The element is on screen though its content is skipped; the reference still counts it.
    assert_eq!(
        tested_around_space(" ", &[("content-visibility", "hidden")]),
        1
    );
}

#[test]
fn hidden_or_transparent_white_space_does_not() {
    assert_eq!(tested_around_space(" ", &[("display", "none")]), 0);
    assert_eq!(tested_around_space(" ", &[("visibility", "hidden")]), 0);
    assert_eq!(tested_around_space(" ", &[("opacity", "0")]), 0);
}

/// `<p>{words before}<span role={role} style={wrap}><span style={inner}>b</span></span><a>the
/// link</a></p>`: whether the link is tested. The inner element is block-level or a `<br>`.
fn tested_after_wrapped(role: Option<&str>, wrap: &[(&str, &str)], br: bool) -> bool {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    b.text(p, "some words before it and more ");
    let attrs: Vec<(&str, &str)> = role.map_or(vec![], |r| vec![("role", r), ("tabindex", "0")]);
    let w = b.el(Some(p), "span", &attrs);
    let inner = b.el(Some(w), if br { "br" } else { "span" }, &[]);
    if !br {
        b.text(inner, "b");
    }
    let a = b.el(Some(p), "a", &[("href", "#"), ("id", "t")]);
    b.text(a, "the link");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.pseudo_style = Some(style(&[("content", "none")]));
    host.styles.insert(
        w.0,
        style(&[wrap, [("display", "inline")].as_slice()].concat()),
    );
    host.styles.insert(
        inner.0,
        style(&[("display", if br { "inline" } else { "block" })]),
    );
    host.styles.insert(a.0, style(&[("display", "inline")]));
    host.boxes.insert(w.0, rect(60.0, 8.0, 10.0, 18.0));
    host.boxes.insert(a.0, rect(100.0, 8.0, 40.0, 18.0));
    host.paint = Some(vec![(a.0, rect(100.0, 8.0, 40.0, 18.0))]);
    let raw = run_rule("link-in-text-block", &snap, &mut host, &[]);
    ["passes", "violations", "incomplete"]
        .iter()
        .flat_map(|g| raw[*g].as_array().cloned().unwrap_or_default())
        .any(|n| n["target"] == serde_json::json!(["#t"]))
}

#[test]
fn nothing_inside_a_widget_cuts_the_run() {
    assert!(tested_after_wrapped(Some("button"), &[], false));
    assert!(tested_after_wrapped(Some("link"), &[], false));
    assert!(tested_after_wrapped(Some("button"), &[], true));
    // A widget too transparent to weigh with the links still keeps its insides.
    assert!(tested_after_wrapped(
        Some("button"),
        &[("opacity", "0")],
        false
    ));
}

#[test]
fn a_block_inside_anything_else_still_cuts_it() {
    assert!(!tested_after_wrapped(None, &[], false));
    assert!(!tested_after_wrapped(Some("tooltip"), &[], false));
}
