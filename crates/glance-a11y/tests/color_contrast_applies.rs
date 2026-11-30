//! Which nodes color-contrast tests (docs/spec/rules-visual-color-contrast-1.md
//! § Applicability), over hand-built snapshots. Node ids: html 0, head 1, body 2, then the
//! elements in the order they are built.

mod support;

use support::contrast::{one_p, run};
use support::replay::{rect, style};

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

#[test]
fn text_owned_by_an_element_without_a_box_is_not_tested() {
    for (display, want) in [("block", true), ("contents", false)] {
        let (snap, p, mut host) = one_p();
        host.styles.insert(p.0, style(&[("display", display)]));
        let r = run(&snap, &mut host);
        assert_eq!(r["result"] != "inapplicable", want, "display {display}");
    }
}
