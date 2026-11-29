//! The observed matrix of docs/spec/concepts-visibility.md, row by row: hidden for everyone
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
        "plain text",
        |b, body, _| span(b, body, &[]),
        [false, true, true],
    ),
    (
        "display:none on self",
        |b, body, h| {
            let s = span(b, body, &[]);
            styled(h, s, &[("display", "none")]);
            s
        },
        [true, false, false],
    ),
    (
        "display:none on parent",
        |b, body, h| {
            let d = b.el(Some(body), "div", &[]);
            styled(h, d, &[("display", "none")]);
            span(b, d, &[])
        },
        [true, false, false],
    ),
    (
        "visibility:hidden",
        |b, body, h| {
            let s = span(b, body, &[]);
            styled(h, s, &[("visibility", "hidden")]);
            s
        },
        [true, false, false],
    ),
    (
        "visibility:hidden parent, visible child",
        |b, body, h| {
            let d = b.el(Some(body), "div", &[]);
            styled(h, d, &[("visibility", "hidden")]);
            span(b, d, &[])
        },
        [false, true, true],
    ),
    (
        "visibility:collapse",
        |b, body, h| {
            let s = span(b, body, &[]);
            styled(h, s, &[("visibility", "collapse")]);
            s
        },
        [true, false, false],
    ),
    (
        "opacity:0 self",
        |b, body, h| {
            let s = span(b, body, &[]);
            styled(h, s, &[("opacity", "0")]);
            s
        },
        [false, true, false],
    ),
    (
        "opacity:0 parent",
        |b, body, h| {
            let d = b.el(Some(body), "div", &[]);
            styled(h, d, &[("opacity", "0")]);
            span(b, d, &[])
        },
        [false, true, false],
    ),
    (
        "hidden attribute (UA display:none)",
        |b, body, h| {
            let s = span(b, body, &[("hidden", "")]);
            styled(h, s, &[("display", "none")]);
            s
        },
        [true, false, false],
    ),
    (
        "hidden=until-found (content-visibility on itself)",
        |b, body, h| {
            let s = span(b, body, &[("hidden", "until-found")]);
            styled(h, s, &[("content-visibility", "hidden")]);
            s
        },
        [false, true, true],
    ),
    (
        "aria-hidden=true self",
        |b, body, _| span(b, body, &[("aria-hidden", "true")]),
        [false, false, true],
    ),
    (
        "aria-hidden=TRUE parent",
        |b, body, _| {
            let d = b.el(Some(body), "div", &[("aria-hidden", " TRUE ")]);
            span(b, d, &[("aria-hidden", "false")])
        },
        [false, false, true],
    ),
    (
        "aria-hidden=false",
        |b, body, _| span(b, body, &[("aria-hidden", "false")]),
        [false, true, true],
    ),
    (
        "inside inert",
        |b, body, _| {
            let d = b.el(Some(body), "div", &[("inert", "")]);
            span(b, d, &[])
        },
        [false, false, true],
    ),
    (
        "1px clip sr-only",
        |b, body, h| {
            let s = span(b, body, &[]);
            styled(
                h,
                s,
                &[
                    ("position", "absolute"),
                    ("clip", "rect(0px, 0px, 0px, 0px)"),
                ],
            );
            h.boxes.insert(s.0, rect(8.0, 8.0, 1.0, 1.0));
            s
        },
        [false, true, false],
    ),
    (
        "clip-path inset(50%)",
        |b, body, h| {
            let s = span(b, body, &[]);
            styled(h, s, &[("clip-path", "inset(50%)")]);
            s
        },
        [false, true, false],
    ),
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

#[test]
fn text_nodes_follow_their_parent() {
    let (mut b, body) = page(Some("en"));
    let d = b.el(Some(body), "div", &[("aria-hidden", "true")]);
    let t = b.text(d, "x");
    let v = b.el(Some(body), "div", &[]);
    let t2 = b.text(v, "y");
    let mut host = ReplayHost::new().with_default_style();
    styled(&mut host, v, &[("visibility", "hidden")]);
    let snap = b.build();
    with_page(&snap, &mut host, |p| {
        assert!(is_hidden_for_at(p, t).unwrap());
        assert!(!is_hidden_for_everyone(p, t).unwrap());
        assert!(is_hidden_for_everyone(p, t2).unwrap());
    });
}

#[test]
fn a_host_error_is_reported_every_time() {
    let (mut b, body) = page(Some("en"));
    let s = span(&mut b, body, &[]);
    let snap = b.build();
    let mut host = ReplayHost::new();
    with_page(&snap, &mut host, |p| {
        assert!(is_hidden_for_at(p, s).is_err());
        assert!(is_hidden_for_at(p, s).is_err(), "a failure is not memoised");
    });
}
