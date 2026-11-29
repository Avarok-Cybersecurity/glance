//! Accessible name over hand-built snapshots: labelled-by, aria-label and native naming
//! (docs/spec/concepts-accessible-name.md, using its examples).

mod support;

use glance_a11y::facts::name::{accessible_name, aria_label, labelledby_text};
use glance_a11y::generated::snapshot_columns::NS_SVG;
use glance_a11y::snapshot::NodeId;
use support::replay::style;
use support::text::{name_of, ua_host, with_text};
use support::{page, with_page};

#[test]
fn labelledby_joins_resolves_and_falls_through() {
    let name = name_of(|b, body| {
        with_text(b, body, "span", &[("id", "l1")], "First");
        with_text(b, body, "span", &[("id", "l2")], "Second");
        b.el(
            Some(body),
            "button",
            &[("aria-labelledby", "l1 l2"), ("aria-label", "ignored")],
        )
    });
    assert_eq!(name, "First Second");
    let not_recursive = name_of(|b, body| {
        with_text(b, body, "span", &[("id", "c2")], "c2text");
        with_text(
            b,
            body,
            "span",
            &[("id", "c1"), ("aria-labelledby", "c2")],
            "c1text",
        );
        b.el(Some(body), "button", &[("aria-labelledby", "c1")])
    });
    assert_eq!(not_recursive, "c1text");
    let fallback = name_of(|b, body| {
        b.el(
            Some(body),
            "button",
            &[("aria-labelledby", "nope"), ("aria-label", "fallback")],
        )
    });
    assert_eq!(fallback, "fallback");
    let own = name_of(|b, body| {
        with_text(
            b,
            body,
            "button",
            &[("id", "me"), ("aria-labelledby", "me")],
            "Self",
        )
    });
    assert_eq!(own, "Self");
}

#[test]
fn labelledby_hidden_targets() {
    let (mut b, body) = page(Some("en"));
    let hidden = b.el(Some(body), "div", &[("id", "h")]);
    b.text(hidden, "Hid");
    with_text(&mut b, hidden, "span", &[], "den");
    let shown = b.el(Some(body), "div", &[("id", "s")]);
    b.text(shown, "Vis");
    let inner = with_text(&mut b, shown, "span", &[], "secret");
    let btn = b.el(Some(body), "button", &[("aria-labelledby", "h")]);
    let btn2 = b.el(Some(body), "button", &[("aria-labelledby", "s")]);
    let snap = b.build();
    let mut host = ua_host(&snap);
    host.styles.insert(hidden.0, style(&[("display", "none")]));
    host.styles.insert(inner.0, style(&[("display", "none")]));
    with_page(&snap, &mut host, |p| {
        assert_eq!(accessible_name(p, btn).unwrap(), "Hidden");
        assert_eq!(accessible_name(p, btn2).unwrap(), "Vis");
        assert_eq!(labelledby_text(p, btn).unwrap(), "Hidden");
    });
}

#[test]
fn labelledby_resolves_only_in_its_own_root() {
    let (mut b, body) = page(Some("en"));
    with_text(&mut b, body, "span", &[("id", "doc")], "Doc");
    let host_el = b.el(Some(body), "div", &[]);
    let root = b.shadow(host_el);
    let btn = with_text(
        &mut b,
        host_el,
        "button",
        &[("aria-labelledby", "doc")],
        "In",
    );
    b.in_root(btn, root);
    b.in_root(NodeId(btn.0 + 1), root);
    let snap = b.build();
    with_page(&snap, &mut ua_host(&snap), |p| {
        assert_eq!(accessible_name(p, btn).unwrap(), "In");
    });
}

#[test]
fn aria_label_trimming() {
    assert_eq!(
        name_of(|b, body| with_text(b, body, "button", &[("aria-label", "Close")], "X")),
        "Close"
    );
    assert_eq!(
        name_of(|b, body| with_text(b, body, "button", &[("aria-label", " ")], "Body")),
        "Body"
    );
    assert_eq!(
        name_of(|b, body| b.el(Some(body), "button", &[("aria-label", "  pad  ")])),
        "pad"
    );
    let (mut b, body) = page(Some("en"));
    let n = b.el(Some(body), "div", &[("aria-label", " x ")]);
    let snap = b.build();
    with_page(&snap, &mut ua_host(&snap), |p| {
        assert_eq!(aria_label(p, n), Some("x"))
    });
}

#[test]
fn native_labels_of_controls() {
    let email = name_of(|b, body| {
        let l = with_text(b, body, "label", &[], "Email ");
        b.el(Some(l), "input", &[])
    });
    assert_eq!(email, "Email");
    let aria_wins = name_of(|b, body| {
        with_text(b, body, "label", &[("for", "i5")], "Lab");
        b.el(Some(body), "input", &[("id", "i5"), ("aria-label", "Aria")])
    });
    assert_eq!(aria_wins, "Aria");
    let two = name_of(|b, body| {
        with_text(b, body, "label", &[("for", "i")], "A");
        let l = with_text(b, body, "label", &[], "B");
        b.el(Some(l), "input", &[("id", "i")])
    });
    assert_eq!(two, "A B");
    let skip_self = name_of(|b, body| {
        let l = with_text(b, body, "label", &[], "Color ");
        let s = b.el(Some(l), "select", &[]);
        let o = with_text(b, s, "option", &[], "Red");
        b.select(o);
        b.text(l, " pick");
        s
    });
    assert_eq!(skip_self, "Color pick");
    let hidden_label = {
        let (mut b, body) = page(Some("en"));
        let l = with_text(&mut b, body, "label", &[("for", "h")], "Gone");
        let i = b.el(Some(body), "input", &[("id", "h")]);
        let snap = b.build();
        let mut host = ua_host(&snap);
        host.styles.insert(l.0, style(&[("display", "none")]));
        with_page(&snap, &mut host, |p| {
            accessible_name(p, i).unwrap().to_string()
        })
    };
    assert_eq!(hidden_label, "");
}

#[test]
fn input_buttons_and_images() {
    let input = |attrs: &'static [(&'static str, &'static str)]| {
        name_of(|b, body| b.el(Some(body), "input", attrs))
    };
    assert_eq!(input(&[("type", "submit")]), "Submit");
    assert_eq!(input(&[("type", "reset")]), "Reset");
    assert_eq!(input(&[("type", "submit"), ("value", "Go")]), "Go");
    assert_eq!(input(&[("type", "button")]), "");
    assert_eq!(input(&[("type", "image")]), "Submit");
    assert_eq!(input(&[("type", "image"), ("alt", "Find")]), "Find");
    assert_eq!(input(&[("title", "T1")]), "T1");
    assert_eq!(input(&[("placeholder", "Search")]), "Search");
    assert_eq!(input(&[("aria-placeholder", "Search")]), "");
    let img = |attrs: &'static [(&'static str, &'static str)]| {
        name_of(|b, body| b.el(Some(body), "img", attrs))
    };
    assert_eq!(img(&[("alt", "")]), "");
    assert_eq!(img(&[]), "");
    assert_eq!(img(&[("alt", "  ")]), "");
    assert_eq!(img(&[("title", "Tip")]), "Tip");
    assert_eq!(img(&[("role", "presentation"), ("alt", "x")]), "");
}

#[test]
fn naming_children_of_native_containers() {
    let fieldset = name_of(|b, body| {
        let f = b.el(Some(body), "fieldset", &[]);
        with_text(b, f, "legend", &[], "Legend");
        b.text(f, "body");
        f
    });
    assert_eq!(fieldset, "Legend");
    let figure = name_of(|b, body| {
        let f = b.el(Some(body), "figure", &[]);
        with_text(b, f, "figcaption", &[], "Cap");
        f
    });
    assert_eq!(figure, "Cap");
    let svg = name_of(|b, body| {
        let s = b.el(Some(body), "svg", &[]);
        b.ns(s, NS_SVG);
        let t = with_text(b, s, "title", &[], "Pic");
        b.ns(t, NS_SVG);
        s
    });
    assert_eq!(svg, "Pic");
    let button = name_of(|b, body| {
        with_text(b, body, "label", &[("for", "b")], "LBtn");
        with_text(b, body, "button", &[("id", "b")], "Content")
    });
    assert_eq!(button, "Content", "DEV: content before the label");
}
