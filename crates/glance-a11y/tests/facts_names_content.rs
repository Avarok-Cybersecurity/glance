//! Accessible name over hand-built snapshots: content traversal, embedded controls and label
//! association (docs/spec/concepts-accessible-name.md, using its examples).

mod support;

use glance_a11y::facts::labels::{explicit_labels, implicit_label, label_text, labels_of};
use glance_a11y::facts::name::{
    TextOptions, accessible_name, accessible_text, collapse_whitespace, subtree_text,
};
use support::replay::style;
use support::text::{name_of, ua_host, with_text};
use support::{page, with_page};

#[test]
fn content_traversal() {
    let link = name_of(|b, body| {
        let a = b.el(Some(body), "a", &[("href", "#")]);
        with_text(b, a, "span", &[("aria-hidden", "true")], "X");
        with_text(
            b,
            a,
            "span",
            &[("hidden", ""), ("aria-hidden", "true")],
            "Y",
        );
        b.text(a, "Z");
        a
    });
    assert_eq!(link, "Z");
    let heading = name_of(|b, body| {
        let h = with_text(b, body, "h2", &[], "Head ");
        with_text(b, h, "span", &[], "ing");
        h
    });
    assert_eq!(heading, "Head ing");
    let logo = name_of(|b, body| {
        let h = b.el(Some(body), "h2", &[]);
        b.el(Some(h), "img", &[("alt", "Logo")]);
        b.text(h, " Title");
        h
    });
    assert_eq!(logo, "Logo Title");
    let blocks = name_of(|b, body| {
        let d = b.el(Some(body), "div", &[]);
        with_text(b, d, "div", &[], "One");
        with_text(b, d, "div", &[], "Two");
        d
    });
    assert_eq!(blocks, "One Two");
    let inline = name_of(|b, body| {
        let d = b.el(Some(body), "div", &[]);
        with_text(b, d, "span", &[], "One");
        with_text(b, d, "span", &[], "Two");
        d
    });
    assert_eq!(inline, "OneTwo");
    let inner = name_of(|b, body| {
        let d = b.el(Some(body), "div", &[]);
        with_text(b, d, "span", &[("aria-label", "Inner")], "x");
        b.text(d, "y");
        d
    });
    assert_eq!(inner, "Innery");
    let br = name_of(|b, body| {
        let d = with_text(b, body, "div", &[], "a");
        b.el(Some(d), "br", &[]);
        b.text(d, "b");
        d
    });
    assert_eq!(br, "a b");
    let abbr = name_of(|b, body| {
        let d = b.el(Some(body), "div", &[]);
        with_text(b, d, "abbr", &[("title", "World Wide Web")], "WWW");
        d
    });
    assert_eq!(abbr, "WWW");
    let empty_img = name_of(|b, body| {
        let btn = b.el(Some(body), "button", &[]);
        b.el(Some(btn), "img", &[("alt", "")]);
        btn
    });
    assert_eq!(empty_img, "");
    let star = name_of(|b, body| {
        let btn = b.el(Some(body), "button", &[]);
        b.el(
            Some(btn),
            "span",
            &[("role", "img"), ("aria-label", "Star rated")],
        );
        btn
    });
    assert_eq!(star, "Star rated");
    let list = name_of(|b, body| {
        let btn = b.el(Some(body), "button", &[]);
        let l = b.el(Some(btn), "div", &[("role", "list")]);
        with_text(b, l, "div", &[("role", "listitem")], "Item");
        btn
    });
    assert_eq!(list, "Item");
    let tooltip = name_of(|b, body| b.el(Some(body), "a", &[("href", "#"), ("title", "Tit")]));
    assert_eq!(tooltip, "Tit");
    let frame = name_of(|b, body| b.el(Some(body), "iframe", &[("title", "Frame")]));
    assert_eq!(frame, "Frame");
}

#[test]
fn whitespace_collapses() {
    assert_eq!(collapse_whitespace("  a \n  b  "), "a b");
    assert_eq!(collapse_whitespace("a\u{a0}\u{a0}b"), "a b");
    assert_eq!(
        name_of(|b, body| with_text(b, body, "div", &[], "  a \n  b  ")),
        "a b"
    );
}

#[test]
fn sr_only_text_counts_and_hidden_text_does_not() {
    let (mut b, body) = page(Some("en"));
    let btn = b.el(Some(body), "button", &[]);
    let sr = with_text(&mut b, btn, "span", &[], "Save");
    let btn2 = b.el(Some(body), "button", &[]);
    let vh = with_text(&mut b, btn2, "span", &[], "Save");
    let snap = b.build();
    let mut host = ua_host(&snap);
    host.styles.insert(
        sr.0,
        style(&[
            ("display", "inline"),
            ("position", "absolute"),
            ("clip", "rect(0px, 0px, 0px, 0px)"),
        ]),
    );
    host.styles.insert(
        vh.0,
        style(&[("display", "inline"), ("visibility", "hidden")]),
    );
    with_page(&snap, &mut host, |p| {
        assert_eq!(accessible_name(p, btn).unwrap(), "Save");
        assert_eq!(accessible_name(p, btn2).unwrap(), "");
    });
}

#[test]
fn embedded_controls() {
    let qty = name_of(|b, body| {
        let d = with_text(b, body, "div", &[("role", "button")], "Qty ");
        b.el(Some(d), "input", &[("value", "3")]);
        d
    });
    assert_eq!(qty, "Qty 3");
    let choose = name_of(|b, body| {
        let d = with_text(b, body, "div", &[("role", "button")], "Choose ");
        let s = b.el(Some(d), "select", &[]);
        with_text(b, s, "option", &[], "Blue");
        let red = with_text(b, s, "option", &[], "Red");
        b.select(red);
        d
    });
    assert_eq!(choose, "Choose Red");
    let range = name_of(|b, body| {
        let d = with_text(b, body, "div", &[("role", "button")], "Vol ");
        b.el(
            Some(d),
            "div",
            &[
                ("role", "slider"),
                ("aria-valuenow", "5"),
                ("aria-valuetext", "five"),
            ],
        );
        d
    });
    assert_eq!(range, "Vol 5", "DEV: aria-valuetext ignored");
    let (mut b, body) = page(Some("en"));
    let empty = b.el(Some(body), "input", &[("aria-label", "Named")]);
    let ta = with_text(&mut b, body, "textarea", &[], "typed");
    b.value(ta, "typed");
    let sel = b.el(Some(body), "select", &[]);
    let opt = with_text(&mut b, sel, "option", &[("selected", "")], "Opt");
    b.select(opt);
    let snap = b.build();
    with_page(&snap, &mut ua_host(&snap), |p| {
        let ctl = TextOptions {
            in_control_context: true,
            in_labelled_by_context: false,
        };
        assert_eq!(accessible_text(p, empty, ctl).unwrap(), "");
        assert_eq!(accessible_name(p, ta).unwrap(), "");
        assert_eq!(accessible_name(p, sel).unwrap(), "");
        assert_eq!(accessible_text(p, sel, ctl).unwrap(), "Opt");
    });
}

#[test]
fn describedby_never_names() {
    let n = name_of(|b, body| {
        with_text(b, body, "span", &[("id", "d")], "Desc");
        with_text(b, body, "button", &[("aria-describedby", "d")], "Name")
    });
    assert_eq!(n, "Name");
}

#[test]
fn label_association_and_text() {
    let (mut b, body) = page(Some("en"));
    let explicit = with_text(&mut b, body, "label", &[("for", "go")], "Go");
    let wrap = with_text(&mut b, body, "label", &[], "Go ");
    let img = b.el(Some(wrap), "input", &[("type", "image"), ("id", "go")]);
    let dup = b.el(Some(body), "input", &[("id", "go")]);
    let snap = b.build();
    with_page(&snap, &mut ua_host(&snap), |p| {
        assert_eq!(explicit_labels(p, img), vec![explicit]);
        assert_eq!(
            explicit_labels(p, dup),
            vec![explicit],
            "the label checks match every element with the id"
        );
        assert_eq!(
            labels_of(p, dup),
            vec![],
            "a name comes only from the label of the first element with the id"
        );
        assert_eq!(implicit_label(p, img), Some(wrap));
        assert_eq!(implicit_label(p, dup), None);
        assert_eq!(
            label_text(p, wrap, img).unwrap(),
            "Go Submit",
            "a labelled button keeps its name; only embedded value controls are skipped"
        );
        assert_eq!(label_text(p, wrap, dup).unwrap(), "Go Submit");
        assert_eq!(subtree_text(p, wrap).unwrap(), "Go Submit");
    });
}
