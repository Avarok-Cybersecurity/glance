//! The observed matrix of docs/spec/concepts-visibility.md, rows 17 onwards: hidden for everyone
//! (H), visible to assistive technology (AT), visible on screen (S).

mod support;

use glance_a11y::facts::at::{is_hidden_for_at, is_visible_to_screen_readers};
use glance_a11y::facts::visibility::{
    is_hidden_for_everyone, is_hidden_visually, is_visible_on_screen,
};
use glance_a11y::snapshot::NodeId;
use support::replay::{rect, style};
use support::{Builder, ReplayHost, page, with_page};

type Setup = fn(&mut Builder, NodeId, &mut ReplayHost) -> NodeId;

fn span(b: &mut Builder, parent: NodeId, attrs: &[(&str, &str)]) -> NodeId {
    let s = b.el(Some(parent), "span", attrs);
    b.text(s, "x");
    s
}

fn styled(h: &mut ReplayHost, n: NodeId, pairs: &[(&str, &str)]) {
    h.styles.insert(n.0, style(pairs));
}

const MATRIX: &[(&str, Setup, [bool; 3])] = &[
    (
        "left:-9999px",
        |b, body, h| {
            let s = span(b, body, &[]);
            h.boxes.insert(s.0, rect(-9999.0, 8.0, 10.0, 18.0));
            s
        },
        [false, true, false],
    ),
    (
        "top:-9999px",
        |b, body, h| {
            let s = span(b, body, &[]);
            h.boxes.insert(s.0, rect(8.0, -9999.0, 10.0, 18.0));
            s
        },
        [false, true, false],
    ),
    (
        "top:5000px below the fold",
        |b, body, h| {
            let s = span(b, body, &[]);
            h.boxes.insert(s.0, rect(8.0, 5000.0, 10.0, 18.0));
            s
        },
        [false, true, true],
    ),
    (
        "inside 0x0 overflow:hidden box",
        |b, body, h| {
            let d = b.el(Some(body), "div", &[]);
            styled(h, d, &[("overflow-x", "hidden"), ("overflow-y", "hidden")]);
            h.boxes.insert(d.0, rect(8.0, 8.0, 0.0, 0.0));
            span(b, d, &[])
        },
        [false, true, false],
    ),
    (
        "inside 0x0 box, overflow visible",
        |b, body, h| {
            let d = b.el(Some(body), "div", &[]);
            h.boxes.insert(d.0, rect(8.0, 8.0, 0.0, 0.0));
            span(b, d, &[])
        },
        [false, true, true],
    ),
    (
        "closed details content",
        |b, body, _| {
            let d = b.el(Some(body), "details", &[]);
            span(b, d, &[])
        },
        [true, false, false],
    ),
    (
        "closed details summary",
        |b, body, _| {
            let d = b.el(Some(body), "details", &[]);
            b.el(Some(d), "summary", &[])
        },
        [false, true, true],
    ),
    (
        "open details content",
        |b, body, _| {
            let d = b.el(Some(body), "details", &[("open", "")]);
            span(b, d, &[])
        },
        [false, true, true],
    ),
    (
        "inside content-visibility:hidden",
        |b, body, h| {
            let d = b.el(Some(body), "div", &[]);
            styled(h, d, &[("content-visibility", "hidden")]);
            span(b, d, &[])
        },
        [true, false, false],
    ),
    (
        "inside closed dialog",
        |b, body, _| {
            let d = b.el(Some(body), "dialog", &[]);
            span(b, d, &[])
        },
        [true, false, false],
    ),
    (
        "inside open dialog",
        |b, body, _| {
            let d = b.el(Some(body), "dialog", &[("open", "")]);
            span(b, d, &[])
        },
        [false, true, true],
    ),
    (
        "below a 10px-high overflow:hidden box",
        |b, body, h| {
            let d = b.el(Some(body), "div", &[]);
            styled(h, d, &[("overflow-x", "hidden"), ("overflow-y", "hidden")]);
            h.boxes.insert(d.0, rect(8.0, 8.0, 100.0, 10.0));
            let s = span(b, d, &[]);
            h.boxes.insert(s.0, rect(8.0, 40.0, 10.0, 18.0));
            s
        },
        [false, true, false],
    ),
    (
        "below a 20px-high overflow:auto box",
        |b, body, h| {
            let d = b.el(Some(body), "div", &[]);
            styled(h, d, &[("overflow-x", "auto"), ("overflow-y", "auto")]);
            h.boxes.insert(d.0, rect(8.0, 8.0, 100.0, 20.0));
            let s = span(b, d, &[]);
            h.boxes.insert(s.0, rect(8.0, 40.0, 10.0, 18.0));
            s
        },
        [false, true, true],
    ),
    (
        "inside a 1.9px-wide overflow:hidden box",
        |b, body, h| narrow(b, body, h, ("hidden", "hidden"), 1.9),
        [false, true, false],
    ),
    (
        "inside a 2px-wide overflow:hidden box",
        |b, body, h| narrow(b, body, h, ("hidden", "hidden"), 2.0),
        [false, true, true],
    ),
    (
        "inside a 1px-wide overflow:clip box",
        |b, body, h| narrow(b, body, h, ("clip", "clip"), 1.0),
        [false, true, true],
    ),
    (
        "inside a 1px-wide box hidden on x only",
        |b, body, h| narrow(b, body, h, ("hidden", "auto"), 1.0),
        [false, true, true],
    ),
    (
        "area of a displayed image map",
        |b, body, h| {
            let map = b.el(Some(body), "map", &[("name", "m")]);
            let area = b.el(Some(map), "area", &[("href", "#")]);
            styled(h, area, &[("display", "none")]);
            b.el(Some(body), "img", &[("usemap", "#m"), ("alt", "x")]);
            area
        },
        [false, true, true],
    ),
    (
        "area of a hidden image's map",
        |b, body, h| {
            let map = b.el(Some(body), "map", &[("name", "m")]);
            let area = b.el(Some(map), "area", &[("href", "#")]);
            styled(h, area, &[("display", "none")]);
            let img = b.el(Some(body), "img", &[("usemap", "#m"), ("alt", "x")]);
            styled(h, img, &[("display", "none")]);
            area
        },
        [true, false, false],
    ),
    (
        "option of a closed select",
        |b, body, _| {
            let sel = b.el(Some(body), "select", &[]);
            b.el(Some(sel), "option", &[])
        },
        [false, true, true],
    ),
];

/// A span inside a `w`px-wide, 20px-high div with overflow `(x, y)`.
fn narrow(
    b: &mut Builder,
    body: NodeId,
    h: &mut ReplayHost,
    (x, y): (&'static str, &'static str),
    w: f64,
) -> NodeId {
    let d = b.el(Some(body), "div", &[]);
    styled(h, d, &[("overflow-x", x), ("overflow-y", y)]);
    h.boxes.insert(d.0, rect(8.0, 8.0, w, 20.0));
    let s = span(b, d, &[]);
    h.boxes.insert(s.0, rect(8.0, 8.0, 40.0, 18.0));
    s
}

#[test]
fn observed_matrix() {
    for (label, setup, [h, at, s]) in MATRIX {
        let (mut b, body) = page(Some("en"));
        let mut host = ReplayHost::new().with_default_style();
        let n = setup(&mut b, body, &mut host);
        let snap = b.build();
        let got = with_page(&snap, &mut host, |p| {
            let hidden = is_hidden_for_everyone(p, n).unwrap();
            let to_at = is_visible_to_screen_readers(p, n).unwrap();
            assert_eq!(
                is_hidden_for_at(p, n).unwrap(),
                !to_at,
                "{label}: AT negation"
            );
            let on = is_visible_on_screen(p, n).unwrap();
            assert_eq!(
                is_hidden_visually(p, n).unwrap(),
                !on,
                "{label}: S negation"
            );
            [hidden, to_at, on]
        });
        assert_eq!(got, [*h, *at, *s], "{label}: [H, AT, S]");
    }
}
