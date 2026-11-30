//! color-contrast over hand-built snapshots (docs/spec/rules-visual-color-contrast-1.md, -2,
//! -3). Node ids: html 0, head 1, body 2, then the elements in the order they are built.

mod support;

use glance_a11y::RunOptions;
use glance_a11y::host::ScrollBox;
use glance_a11y::snapshot::{NodeId, Snapshot};
use serde_json::{Value, json};
use support::replay::{rect, style};
use support::{ReplayHost, page};

const UNDEFINED: &str = "$glance:undefined";

fn run(snap: &Snapshot, host: &mut ReplayHost) -> Value {
    let opts = RunOptions::for_rules(&["color-contrast"]).unwrap();
    let out = glance_a11y::run(snap, host, &opts).unwrap();
    serde_json::from_str::<Value>(&out.to_json().unwrap()).unwrap()["rules"][0].clone()
}

/// The default test style, with pseudo-elements that generate nothing.
fn contrast_host() -> ReplayHost {
    let mut host = ReplayHost::new().with_default_style();
    host.pseudo_style = Some(style(&[("content", "none")]));
    host.styles.insert(1, style(&[("display", "none")]));
    host
}

/// `<body><p>Some text</p></body>`, the paragraph's text box at (8, 8, 80, 18).
fn one_p() -> (Snapshot, NodeId, ReplayHost) {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    let t = b.text(p, "Some text");
    let mut host = contrast_host();
    host.rects.insert(t.0, vec![rect(8.0, 8.0, 80.0, 18.0)]);
    host.boxes.insert(0, rect(0.0, 0.0, 1280.0, 900.0));
    host.boxes.insert(2, rect(0.0, 0.0, 1280.0, 900.0));
    (b.build(), p, host)
}

fn data(r: &Value, group: &str) -> Value {
    r[group][0]["any"][0]["data"].clone()
}

#[test]
fn grey_text_on_white_fails_with_the_full_data_shape() {
    let (snap, p, mut host) = one_p();
    host.styles
        .insert(p.0, style(&[("color", "rgb(119, 119, 119)")]));
    let r = run(&snap, &mut host);
    assert_eq!(r["result"], "failed");
    let d = data(&r, "violations");
    let keys: Vec<&String> = d.as_object().unwrap().keys().collect();
    assert_eq!(
        keys,
        [
            "fgColor",
            "bgColor",
            "contrastRatio",
            "fontSize",
            "fontWeight",
            "messageKey",
            "expectedContrastRatio",
            "shadowColor",
            "colorParse"
        ]
    );
    assert_eq!(d["fgColor"], "#777777");
    assert_eq!(d["bgColor"], "#ffffff");
    assert_eq!(d["contrastRatio"], json!(4.47));
    assert_eq!(d["messageKey"], Value::Null);
    assert_eq!(d["expectedContrastRatio"], "4.5:1");
    assert_eq!(host.hit_calls, 0, "no other box at the point: no hit test");
}

#[test]
fn black_text_passes_without_related_nodes() {
    let (snap, _, mut host) = one_p();
    let r = run(&snap, &mut host);
    assert_eq!(r["result"], "passed");
    assert_eq!(data(&r, "passes")["messageKey"], json!({ UNDEFINED: true }));
    assert_eq!(r["passes"][0]["any"][0]["related"], json!([]));
}

#[test]
fn an_ancestor_background_is_the_background() {
    let (snap, p, mut host) = one_p();
    host.styles
        .insert(p.0, style(&[("color", "rgb(119, 119, 119)")]));
    host.styles
        .insert(2, style(&[("background-color", "rgb(0, 0, 0)")]));
    let r = run(&snap, &mut host);
    assert_eq!(data(&r, "passes")["bgColor"], "#000000");
}

/// Adds a sibling `div` after the paragraph whose box covers the text.
fn with_cover(position: &str) -> (Snapshot, NodeId, NodeId, ReplayHost) {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    let t = b.text(p, "Some text");
    let cover = b.el(Some(body), "div", &[]);
    let mut host = contrast_host();
    host.rects.insert(t.0, vec![rect(8.0, 8.0, 80.0, 18.0)]);
    host.boxes.insert(0, rect(0.0, 0.0, 1280.0, 900.0));
    host.boxes.insert(2, rect(0.0, 0.0, 1280.0, 900.0));
    host.styles.insert(
        cover.0,
        style(&[("position", position), ("background-color", "rgb(0, 0, 0)")]),
    );
    (b.build(), p, cover, host)
}

#[test]
fn a_box_above_the_text_is_a_background_overlap() {
    let (snap, p, cover, mut host) = with_cover("absolute");
    host.hits = Some(vec![cover, p, NodeId(2), NodeId(0)]);
    let r = run(&snap, &mut host);
    assert_eq!(r["result"], "cantTell");
    assert_eq!(data(&r, "incomplete")["messageKey"], "bgOverlap");
    assert_eq!(
        host.hit_calls, 1,
        "a foreign box at the point asks the page"
    );
}

#[test]
fn a_fixed_box_is_ignored_without_a_hit_test() {
    let (snap, _, _, mut host) = with_cover("fixed");
    let r = run(&snap, &mut host);
    assert_eq!(r["result"], "passed");
    assert_eq!(host.hit_calls, 0);
}

#[test]
fn a_four_direction_outline_darkens_background_and_shadow() {
    let (snap, p, mut host) = one_p();
    let ring = "rgb(0, 0, 0) 1px 0px 0px, rgb(0, 0, 0) -1px 0px 0px, \
                rgb(0, 0, 0) 0px 1px 0px, rgb(0, 0, 0) 0px -1px 0px";
    host.styles.insert(
        p.0,
        style(&[("color", "rgb(255, 255, 255)"), ("text-shadow", ring)]),
    );
    let d = data(&run(&snap, &mut host), "passes");
    assert_eq!(d["bgColor"], "#8a8a8a");
    assert_eq!(d["shadowColor"], "#4b4b4b");
    assert_eq!(d["contrastRatio"], json!(8.79));
}

#[test]
fn two_one_axis_directions_cannot_be_judged() {
    let (snap, p, mut host) = one_p();
    let pair = "rgb(0, 0, 0) 1px 0px 0px, rgb(0, 0, 0) -1px 0px 0px";
    host.styles.insert(p.0, style(&[("text-shadow", pair)]));
    let r = run(&snap, &mut host);
    assert_eq!(
        data(&r, "incomplete"),
        json!({"messageKey": "complexTextShadows"})
    );
}

#[test]
fn disabled_and_inert_text_is_inapplicable() {
    for attr in [("aria-disabled", "true"), ("inert", "")] {
        let (mut b, body) = page(Some("en"));
        let p = b.el(Some(body), "p", &[attr]);
        let t = b.text(p, "Some text");
        let mut host = ReplayHost::new().with_default_style();
        host.rects.insert(t.0, vec![rect(8.0, 8.0, 80.0, 18.0)]);
        let r = run(&b.build(), &mut host);
        assert_eq!(r["result"], "inapplicable", "{attr:?}");
    }
}

#[test]
fn a_clipped_last_text_node_is_inapplicable() {
    let (snap, _, mut host) = one_p();
    let clip = style(&[("overflow-x", "hidden"), ("overflow-y", "hidden")]);
    host.styles.insert(2, clip);
    host.boxes.insert(2, rect(0.0, 100.0, 1280.0, 800.0));
    assert_eq!(run(&snap, &mut host)["result"], "inapplicable");
}

fn result_for_text(text: &str) -> Value {
    let (mut b, body) = page(Some("en"));
    let p = b.el(Some(body), "p", &[]);
    let t = b.text(p, text);
    let mut host = contrast_host();
    host.rects.insert(t.0, vec![rect(8.0, 8.0, 80.0, 18.0)]);
    run(&b.build(), &mut host)["result"].clone()
}

#[test]
fn punctuation_alone_is_not_text_unless_spaced() {
    for t in ["—", "!!", "—…", " € ", "、"] {
        assert_eq!(result_for_text(t), "inapplicable", "{t:?}");
    }
    for t in ["! ?", "¿", "«»", "word"] {
        assert_ne!(result_for_text(t), "inapplicable", "{t:?}");
    }
}

#[test]
fn text_scrolled_up_inside_a_scroller_is_still_tested() {
    let (mut b, body) = page(Some("en"));
    let scroller = b.el(Some(body), "div", &[]);
    let p = b.el(Some(scroller), "p", &[]);
    let t = b.text(p, "Some text");
    let snap = b.build();
    let mut host = contrast_host();
    let scrolls = style(&[("overflow-x", "auto"), ("overflow-y", "auto")]);
    host.styles.insert(scroller.0, scrolls);
    host.boxes.insert(scroller.0, rect(8.0, 8.0, 300.0, 60.0));
    host.boxes.insert(p.0, rect(8.0, -192.0, 300.0, 18.0));
    host.rects.insert(t.0, vec![rect(8.0, -192.0, 80.0, 18.0)]);
    let at_top = ScrollBox {
        client_width: 300.0,
        client_height: 60.0,
        scroll_width: 300.0,
        scroll_height: 460.0,
        scroll_left: 0.0,
        scroll_top: 0.0,
    };
    host.scrolls.insert(scroller.0, at_top);
    assert_eq!(run(&snap, &mut host)["result"], "inapplicable");
    let back = ScrollBox {
        scroll_top: 200.0,
        ..at_top
    };
    host.scrolls.insert(scroller.0, back);
    assert_ne!(run(&snap, &mut host)["result"], "inapplicable");
}

#[test]
fn only_a_tiny_box_hidden_on_both_axes_hides_its_text() {
    for (x, y, want) in [
        ("hidden", "hidden", false),
        ("hidden", "auto", true),
        ("clip", "clip", true),
    ] {
        let (snap, p, mut host) = one_p();
        host.styles
            .insert(p.0, style(&[("overflow-x", x), ("overflow-y", y)]));
        host.boxes.insert(p.0, rect(8.0, 8.0, 1.0, 18.0));
        let r = run(&snap, &mut host);
        assert_eq!(r["result"] != "inapplicable", want, "overflow {x} {y}");
    }
}
