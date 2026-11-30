//! color-contrast: a line of text that the element's own `overflow: hidden` or `clip` cuts
//! away wholly takes no part in judging what is under the text (x-clip-tiny-hidden-2,
//! x-clip-tiny-clip, x-clip-tiny-hidden-clip; docs/spec/rules-visual-color-contrast-4.md).

mod support;

use support::contrast::{contrast_host, run};
use support::page;
use support::replay::{rect, style};

/// `<span>` 2px wide and 20px high with the given overflow, holding two lines of text, the
/// second wholly below the box.
fn two_lines_in_narrow_box(overflow: &'static str) -> String {
    let (mut b, body) = page(Some("en"));
    let span = b.el(Some(body), "span", &[]);
    let t = b.text(span, "Log in");
    let mut host = contrast_host();
    let s = style(&[
        ("display", "block"),
        ("overflow-x", overflow),
        ("overflow-y", overflow),
    ]);
    host.styles.insert(span.0, s);
    host.boxes.insert(0, rect(0.0, 0.0, 1280.0, 900.0));
    // The body is only as high as the span, so a point below the span is outside it too.
    host.boxes.insert(2, rect(8.0, 8.0, 1264.0, 20.0));
    host.boxes.insert(span.0, rect(8.0, 8.0, 2.0, 20.0));
    let lines = vec![rect(8.0, 8.0, 26.0, 22.0), rect(8.0, 30.0, 12.0, 22.0)];
    host.rects.insert(t.0, lines);
    let r = run(&b.build(), &mut host);
    r["result"].as_str().unwrap().to_string()
}

#[test]
fn a_line_cut_away_by_hidden_or_clip_overflow_is_left_out() {
    assert_eq!(two_lines_in_narrow_box("hidden"), "passed");
    assert_eq!(two_lines_in_narrow_box("clip"), "passed");
}
