//! Elements without a computed style: Chrome computes none for the descendants of `<video>`
//! and `<audio>` (every property reads ""). docs/spec/concepts-visibility.md, "Elements with no
//! computed style".

mod support;

use glance_a11y::style::{Display, STYLE_PROPERTIES, StyleRow, Visibility};
use support::replay::{rect, style};
use support::rule_pages::check_page;

fn uncomputed() -> StyleRow {
    StyleRow::parse(&[""; STYLE_PROPERTIES.len()]).unwrap()
}

#[test]
fn an_all_empty_row_parses_as_uncomputed() {
    let s = uncomputed();
    assert_eq!(s.display, Display::Uncomputed);
    assert_eq!(s.visibility, Visibility::Uncomputed);
    assert!(s.opacity.is_nan());
    assert_eq!(s.color, "");
}

#[test]
fn one_empty_value_in_a_computed_row_is_still_an_error() {
    let mut values = vec!["x"; STYLE_PROPERTIES.len()];
    for (v, p) in values.iter_mut().zip(STYLE_PROPERTIES) {
        *v = match p {
            "visibility" => "",
            "opacity" | "font-weight" => "1",
            _ => "none",
        };
    }
    assert!(StyleRow::parse(&values).is_err());
}

#[test]
fn media_fallback_content_is_not_hidden() {
    let (r, n) = check_page("image-alt", |b, body, host| {
        let video = b.el(Some(body), "video", &[("controls", "")]);
        let img = b.el(Some(video), "img", &[("src", "a.png")]);
        host.styles.insert(img.0, uncomputed());
    });
    assert_eq!(r, "failed");
    assert_eq!(n.len(), 1);
}

fn blink_in_video(video_style: &'static [(&'static str, &'static str)]) -> String {
    let (r, _) = check_page("blink", |b, body, host| {
        let video = b.el(Some(body), "video", &[]);
        let blink = b.el(Some(video), "blink", &[]);
        host.styles.insert(video.0, style(video_style));
        host.styles.insert(blink.0, uncomputed());
        host.boxes.insert(blink.0, rect(0.0, 0.0, 0.0, 0.0));
    });
    r
}

#[test]
fn media_fallback_has_no_box_of_its_own_to_put_off_screen() {
    assert_eq!(
        blink_in_video(&[]),
        "failed",
        "0x0 at the origin is still on screen"
    );
    assert_eq!(
        blink_in_video(&[("visibility", "hidden")]),
        "failed",
        "visibility is not inherited into an uncomputed style"
    );
    assert_eq!(
        blink_in_video(&[("opacity", "0")]),
        "passed",
        "a transparent ancestor still hides it"
    );
}
