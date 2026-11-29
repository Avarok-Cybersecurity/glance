//! Accessible name and text over hand-built snapshots, one test per rule of
//! docs/spec/concepts-accessible-name.md, using its examples.

mod support;

use glance_a11y::facts::labels::{explicit_labels, implicit_label, label_text};
use glance_a11y::facts::name::{
    TextOptions, accessible_name, accessible_text, aria_label, collapse_whitespace,
    labelledby_text, subtree_text,
};
use glance_a11y::generated::snapshot_columns::NS_SVG;
use glance_a11y::snapshot::{NodeId, Snapshot};
use support::replay::style;
use support::{Builder, ReplayHost, page, with_page};

const INLINE: &[&str] = &[
    "span", "a", "img", "abbr", "b", "label", "input", "select", "button", "svg",
];

/// Elements get the UA's display: inline for phrasing elements, block otherwise.
fn ua_host(snap: &Snapshot) -> ReplayHost {
    let mut h = ReplayHost::new().with_default_style();
    for n in snap.nodes().filter(|&n| snap.is_element(n)) {
        if INLINE.contains(&snap.tag(n)) {
            h.styles.insert(n.0, style(&[("display", "inline")]));
        }
    }
    h
}

fn name_of(build: impl FnOnce(&mut Builder, NodeId) -> NodeId) -> String {
    let (mut b, body) = page(Some("en"));
    let n = build(&mut b, body);
    let snap = b.build();
    with_page(&snap, &mut ua_host(&snap), |p| {
        accessible_name(p, n).unwrap().to_string()
    })
}

fn with_text(
    b: &mut Builder,
    parent: NodeId,
    tag: &str,
    attrs: &[(&str, &str)],
    text: &str,
) -> NodeId {
    let n = b.el(Some(parent), tag, attrs);
    b.text(n, text);
    n
}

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
            vec![],
            "only the first element with the id"
        );
        assert_eq!(implicit_label(p, img), Some(wrap));
        assert_eq!(implicit_label(p, dup), None);
        assert_eq!(label_text(p, wrap).unwrap(), "Go Submit");
        assert_eq!(subtree_text(p, wrap).unwrap(), "Go Submit");
    });
}
