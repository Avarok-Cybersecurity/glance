//! Focusability and tab order over hand-built snapshots (docs/spec/concepts-focus-lang.md).

mod support;

use glance_a11y::facts::focus::{
    is_disabled, is_focusable, is_natively_focusable, is_tabbable, parse_tabindex,
};
use glance_a11y::generated::snapshot_columns::NS_SVG;
use glance_a11y::snapshot::NodeId;
use support::replay::style;
use support::{Builder, ReplayHost, page, with_page};

/// (focusable, tabbable) of the node `build` returns.
fn focus(build: impl FnOnce(&mut Builder, NodeId, &mut ReplayHost) -> NodeId) -> (bool, bool) {
    let (mut b, body) = page(Some("en"));
    let mut host = ReplayHost::new().with_default_style();
    let n = build(&mut b, body, &mut host);
    let snap = b.build();
    with_page(&snap, &mut host, |p| {
        (is_focusable(p, n).unwrap(), is_tabbable(p, n).unwrap())
    })
}

fn el(tag: &'static str, attrs: &'static [(&'static str, &'static str)]) -> (bool, bool) {
    focus(|b, body, _| b.el(Some(body), tag, attrs))
}

#[test]
fn natively_focusable_elements() {
    assert_eq!(el("a", &[("href", "#")]), (true, true));
    assert_eq!(el("a", &[]), (false, false));
    assert_eq!(el("button", &[]), (true, true));
    assert_eq!(el("select", &[]), (true, true));
    assert_eq!(el("textarea", &[]), (true, true));
    assert_eq!(el("input", &[("type", "checkbox")]), (true, true));
    assert_eq!(el("input", &[("type", "HIDDEN")]), (false, false));
    let summaries = focus(|b, body, _| {
        // Open, so the second summary is rendered and only its position decides.
        let d = b.el(Some(body), "details", &[("open", "")]);
        b.el(Some(d), "summary", &[]);
        b.el(Some(d), "summary", &[])
    });
    assert_eq!(
        summaries,
        (true, true),
        "any rendered summary (aria-hidden-focus case 45)"
    );
    let lone = focus(|b, body, _| b.el(Some(body), "summary", &[]));
    assert_eq!(lone, (true, true), "a summary outside details");
    let svg_a = focus(|b, body, _| {
        let a = b.el(Some(body), "a", &[("xlink:href", "#")]);
        b.ns(a, NS_SVG);
        a
    });
    assert_eq!(svg_a, (true, true));
}

#[test]
fn deviations_are_not_focusable() {
    assert_eq!(el("iframe", &[]), (false, false));
    assert_eq!(el("video", &[("controls", "")]), (false, false));
    assert_eq!(el("audio", &[("controls", "")]), (false, false));
    assert_eq!(el("div", &[("contenteditable", "true")]), (false, false));
}

#[test]
fn tabindex_values() {
    assert_eq!(el("div", &[("tabindex", " 0 ")]), (true, true));
    assert_eq!(el("div", &[("tabindex", "-1")]), (true, false));
    assert_eq!(el("div", &[("tabindex", "5")]), (true, true));
    assert_eq!(el("div", &[("tabindex", "abc")]), (false, false));
    assert_eq!(el("div", &[("tabindex", "")]), (false, false));
    assert_eq!(el("button", &[("tabindex", "-1")]), (true, false));
    assert_eq!(parse_tabindex("+3x"), Some(3));
    assert_eq!(parse_tabindex("-"), None);
}

#[test]
fn disabled_inert_and_hidden() {
    assert_eq!(el("button", &[("disabled", "")]), (false, false));
    assert_eq!(el("button", &[("aria-disabled", "true")]), (true, true));
    let in_fieldset = focus(|b, body, _| {
        let f = b.el(Some(body), "fieldset", &[("disabled", "")]);
        b.el(Some(f), "input", &[])
    });
    assert_eq!(in_fieldset, (false, false));
    let in_first_legend = focus(|b, body, _| {
        let f = b.el(Some(body), "fieldset", &[("disabled", "")]);
        let l = b.el(Some(f), "legend", &[]);
        b.el(Some(l), "input", &[])
    });
    assert_eq!(in_first_legend, (true, true));
    let in_second_legend = focus(|b, body, _| {
        let f = b.el(Some(body), "fieldset", &[("disabled", "")]);
        b.el(Some(f), "legend", &[]);
        let l = b.el(Some(f), "legend", &[]);
        b.el(Some(l), "input", &[])
    });
    assert_eq!(in_second_legend, (false, false));
    let inert = focus(|b, body, _| {
        let d = b.el(Some(body), "div", &[("inert", "")]);
        b.el(Some(d), "button", &[])
    });
    assert_eq!(inert, (false, false));
    let hidden = focus(|b, body, h| {
        let n = b.el(Some(body), "button", &[]);
        h.styles.insert(n.0, style(&[("visibility", "hidden")]));
        n
    });
    assert_eq!(hidden, (false, false));
    let transparent = focus(|b, body, h| {
        let n = b.el(Some(body), "button", &[]);
        h.styles.insert(n.0, style(&[("opacity", "0")]));
        n
    });
    assert_eq!(transparent, (true, true));
}

#[test]
fn image_map_areas() {
    let (mut b, body) = page(Some("en"));
    let used = b.el(Some(body), "map", &[("name", "m")]);
    let a1 = b.el(Some(used), "area", &[("href", "#")]);
    let a2 = b.el(Some(used), "area", &[]);
    b.el(Some(body), "img", &[("usemap", "#m")]);
    let unused = b.el(Some(body), "map", &[("name", "u")]);
    let a3 = b.el(Some(unused), "area", &[("href", "#")]);
    let opt = b.el(Some(body), "option", &[("disabled", "")]);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new().with_default_style(), |p| {
        assert!(is_natively_focusable(p, a1));
        assert!(!is_natively_focusable(p, a2));
        assert!(
            is_natively_focusable(p, a3),
            "a map no image uses (case 45)"
        );
        assert!(is_disabled(p, opt));
    });
}
