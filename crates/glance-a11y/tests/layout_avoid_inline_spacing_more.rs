//! avoid-inline-spacing: deferring keywords, the font of the text reached, and line detection
//! (docs/spec/rules-visual-layout.md).

mod support;

use glance_a11y::host::InlineDeclaration;
use serde_json::{Value, json};
use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

type Groups = Vec<(String, Vec<(String, Value)>)>;

fn decl(name: &str, value: &str) -> InlineDeclaration {
    InlineDeclaration {
        name: name.into(),
        value: value.into(),
        important: true,
    }
}

/// `<div style>` holding `<p>` with text; the div declares `inline`, styles as given, the text
/// laid out in runs at the given tops, each 23px high.
fn run(
    inline: InlineDeclaration,
    div: &[(&str, &str)],
    p: &[(&str, &str)],
    tops: &[f64],
) -> Groups {
    let (mut b, body) = page(Some("en"));
    let d = b.el(Some(body), "div", &[("style", "x")]);
    let para = b.el(Some(d), "p", &[]);
    let t = b.text(para, "Some text");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(d.0, style(div));
    host.styles.insert(para.0, style(p));
    host.inline.insert(d.0, vec![inline]);
    let runs = tops.iter().map(|&y| rect(8.0, y, 60.0, 23.0)).collect();
    host.rects.insert(t.0, runs);
    nodes(&run_rule("avoid-inline-spacing", &snap, &mut host, &[]))
}

fn letter_data(g: &Groups) -> &Value {
    &g[0].1[0].1
}

#[test]
fn spacing_is_judged_against_the_font_of_the_text_it_reaches() {
    let ls = [("letter-spacing", "2px"), ("font-size", "16px")];
    let p = [("letter-spacing", "2px"), ("font-size", "10px")];
    let g = run(decl("letter-spacing", "2px"), &ls, &p, &[8.0]);
    assert_eq!(letter_data(&g), &json!({"value": 0.2, "minValue": 0.12}));
}

#[test]
fn spacing_that_reaches_no_text_passes_without_data() {
    let div = [("letter-spacing", "1.6px"), ("font-size", "16px")];
    let p = [("letter-spacing", "3.2px"), ("font-size", "16px")];
    let g = run(decl("letter-spacing", "0.1em"), &div, &p, &[8.0]);
    assert_eq!(g[0].0, "passes");
    assert_eq!(letter_data(&g), &Value::Null);
}

#[test]
fn a_deferring_keyword_passes_with_the_keyword_as_value() {
    let div = [("letter-spacing", "1.6px")];
    for kw in ["inherit", "Unset", "revert"] {
        let g = run(decl("letter-spacing", kw), &div, &div, &[8.0]);
        assert_eq!(g[0].0, "passes", "{kw}");
        let want = json!({"value": kw.to_ascii_lowercase(), "minValue": 0.12});
        assert_eq!(letter_data(&g), &want, "{kw}");
    }
}

#[test]
fn runs_overlapping_by_more_than_two_px_share_a_line() {
    let div = [("line-height", "20px"), ("font-size", "20px")];
    let lh = || decl("line-height", "20px");
    let one = run(lh(), &div, &div, &[18.0, 38.0, 58.0]);
    assert_eq!(one[0].0, "passes", "3px overlaps chain into one line");
    let two = run(lh(), &div, &div, &[18.0, 39.0]);
    assert_eq!(two[0].0, "violations", "2px overlap: two lines");
}

/// Text scrolled up inside an `overflow: auto` box can be scrolled back to, so it is reachable
/// (color-contrast/x-root-scrolled-*).
#[test]
fn text_scrolled_up_inside_a_scroller_still_applies() {
    let (mut b, body) = page(Some("en"));
    let s = b.el(Some(body), "div", &[]);
    let para = b.el(Some(s), "p", &[("style", "x")]);
    let t = b.text(para, "Some text");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(s.0, style(&[("overflow-y", "auto")]));
    host.boxes.insert(s.0, rect(8.0, 8.0, 1264.0, 60.0));
    host.boxes.insert(para.0, rect(8.0, -192.0, 1264.0, 22.0));
    host.rects.insert(t.0, vec![rect(8.0, -192.0, 60.0, 22.0)]);
    host.inline.insert(para.0, vec![]);
    host.scrolls.insert(
        s.0,
        glance_a11y::host::ScrollBox {
            client_width: 1264.0,
            client_height: 60.0,
            scroll_width: 1264.0,
            scroll_height: 422.0,
            scroll_left: 0.0,
            scroll_top: 200.0,
        },
    );
    let g = nodes(&run_rule("avoid-inline-spacing", &snap, &mut host, &[]));
    assert_eq!(g.len(), 1, "{g:?}");
}

/// `<video>` holding `<p style>` with text; the p has no computed style (Chrome's media
/// fallback content) and the video the given style and box.
fn in_video(video: &[(&str, &str)], at: f64) -> Groups {
    let (mut b, body) = page(Some("en"));
    let v = b.el(Some(body), "video", &[]);
    let para = b.el(Some(v), "p", &[("style", "x")]);
    let t = b.text(para, "Fallback");
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let none = [""; glance_a11y::style::STYLE_PROPERTIES.len()];
    host.styles.insert(v.0, style(video));
    host.boxes.insert(v.0, rect(at, 8.0, 300.0, 150.0));
    host.styles
        .insert(para.0, glance_a11y::style::StyleRow::parse(&none).unwrap());
    host.boxes.insert(para.0, rect(0.0, 0.0, 0.0, 0.0));
    host.rects.insert(t.0, vec![]);
    host.inline
        .insert(para.0, vec![decl("letter-spacing", "0")]);
    nodes(&run_rule("avoid-inline-spacing", &snap, &mut host, &[]))
}

#[test]
fn media_fallback_text_applies_and_its_spacing_cannot_be_told() {
    let g = in_video(&[], 8.0);
    assert_eq!(g.len(), 1, "{g:?}");
    assert_eq!(g[0].0, "incomplete");
    assert_eq!(letter_data(&g), &json!({"value": "", "minValue": 0.12}));
    assert_eq!(
        in_video(&[("opacity", "0")], 8.0).len(),
        0,
        "a hidden ancestor hides it"
    );
    let off = in_video(&[("position", "absolute")], -9999.0);
    assert_eq!(
        off.len(),
        1,
        "the media element's own position does not move its text"
    );
}
