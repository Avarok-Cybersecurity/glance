//! Being cut off by an ancestor's overflow (docs/spec/concepts-visibility.md section 3): only
//! `overflow: hidden` cuts off, and a box with no area is outside any such ancestor.

mod support;

use support::replay::{rect, style};
use support::rule_pages::check_page;

/// blink's outcome for a blink at `own` inside a 500x300 box at (8, 8) with `overflow`.
fn blink_in(overflow: &'static str, own: (f64, f64, f64, f64)) -> String {
    let (r, _) = check_page("blink", |b, body, host| {
        let div = b.el(Some(body), "div", &[]);
        let blink = b.el(Some(div), "blink", &[]);
        let s = style(&[("overflow-x", overflow), ("overflow-y", overflow)]);
        host.styles.insert(div.0, s);
        host.boxes.insert(div.0, rect(8.0, 8.0, 500.0, 300.0));
        host.boxes.insert(blink.0, rect(own.0, own.1, own.2, own.3));
    });
    r
}

#[test]
fn overflow_clip_does_not_cut_off() {
    assert_eq!(blink_in("clip", (900.0, 8.0, 10.0, 10.0)), "failed");
    assert_eq!(blink_in("hidden", (900.0, 8.0, 10.0, 10.0)), "passed");
}

#[test]
fn a_box_without_area_is_cut_off_by_hidden_overflow() {
    assert_eq!(blink_in("hidden", (8.0, 8.0, 10.0, 10.0)), "failed");
    for own in [
        (8.0, 8.0, 0.0, 0.0),
        (8.0, 8.0, 10.0, 0.0),
        (8.0, 8.0, 0.0, 10.0),
    ] {
        assert_eq!(blink_in("hidden", own), "passed", "{own:?}");
        assert_eq!(blink_in("visible", own), "failed", "{own:?}");
    }
}

/// blink's outcome for a blink at (8, 8, 100, 20) inside a `w` x `h` box with hidden overflow.
fn blink_in_tiny(w: f64, h: f64) -> String {
    let (r, _) = check_page("blink", |b, body, host| {
        let div = b.el(Some(body), "div", &[]);
        let blink = b.el(Some(div), "blink", &[]);
        let s = style(&[("overflow-x", "hidden"), ("overflow-y", "hidden")]);
        host.styles.insert(div.0, s);
        host.boxes.insert(div.0, rect(8.0, 8.0, w, h));
        host.boxes.insert(blink.0, rect(8.0, 8.0, 100.0, 20.0));
    });
    r
}

#[test]
fn a_hidden_overflow_box_under_2px_either_way_hides_its_content() {
    assert_eq!(blink_in_tiny(1.9, 10.0), "passed");
    assert_eq!(blink_in_tiny(10.0, 1.9), "passed");
    assert_eq!(blink_in_tiny(2.0, 10.0), "failed");
    assert_eq!(blink_in_tiny(2.0, 2.0), "failed");
}

#[test]
fn a_display_contents_element_has_no_box_to_put_off_screen() {
    let (r, _) = check_page("blink", |b, body, host| {
        let blink = b.el(Some(body), "blink", &[]);
        host.styles
            .insert(blink.0, style(&[("display", "contents")]));
        host.boxes.insert(blink.0, rect(0.0, 0.0, 0.0, 0.0));
    });
    assert_eq!(r, "failed");
}
