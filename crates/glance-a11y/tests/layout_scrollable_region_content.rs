//! scrollable-region-focusable: which elements below the fold count as content to scroll to
//! (docs/spec/rules-visual-layout.md, #srf-content-kinds).

mod support;

use glance_a11y::host::ScrollBox;
use support::outcome::{nodes, run_rule};
use support::replay::{rect, style};
use support::{ReplayHost, page};

/// A 50px-high scroller holding one `tag` element with `attrs` and `own` style, wholly below
/// its box: the outcome group, or "" when the rule does not apply.
fn below(tag: &str, attrs: &[(&str, &str)], own: &[(&str, &str)]) -> String {
    let (mut b, body) = page(Some("en"));
    let div = b.el(Some(body), "div", &[]);
    let e = b.el(Some(div), tag, attrs);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let scroller = [("overflow-x", "auto"), ("overflow-y", "auto")];
    host.styles.insert(div.0, style(&scroller));
    host.styles.insert(e.0, style(own));
    host.boxes.insert(div.0, rect(8.0, 8.0, 300.0, 50.0));
    host.boxes.insert(e.0, rect(8.0, 208.0, 20.0, 20.0));
    host.scrolls.insert(
        div.0,
        ScrollBox {
            client_width: 300.0,
            client_height: 50.0,
            scroll_width: 300.0,
            scroll_height: 228.0,
            scroll_left: 0.0,
            scroll_top: 0.0,
        },
    );
    let r = run_rule("scrollable-region-focusable", &snap, &mut host, &[]);
    nodes(&r).first().map(|g| g.0.clone()).unwrap_or_default()
}

#[test]
fn form_controls_and_media_below_the_fold_are_content() {
    assert_eq!(below("input", &[], &[]), "passes");
    assert_eq!(below("textarea", &[("tabindex", "-1")], &[]), "incomplete");
    assert_eq!(below("button", &[("disabled", "")], &[]), "violations");
    assert_eq!(below("svg", &[], &[]), "violations");
    assert_eq!(below("audio", &[], &[]), "violations");
    assert_eq!(
        below("meter", &[], &[]),
        "violations",
        "by its implicit role"
    );
    assert_eq!(
        below("input", &[], &[("visibility", "hidden")]),
        "violations"
    );
}

#[test]
fn some_roles_are_content_and_an_explicit_role_decides() {
    assert_eq!(below("div", &[("role", "textbox")], &[]), "violations");
    assert_eq!(below("div", &[("role", "img")], &[]), "violations");
    assert_eq!(
        below("div", &[("role", "button"), ("tabindex", "0")], &[]),
        ""
    );
    assert_eq!(below("img", &[("role", "presentation")], &[]), "");
    assert_eq!(below("img", &[("alt", "")], &[]), "violations");
}

#[test]
fn an_embed_or_a_hidden_input_is_not_content() {
    assert_eq!(below("embed", &[], &[]), "");
    assert_eq!(below("input", &[("type", "hidden")], &[]), "");
}

/// A `display: none` control lies at the page origin, outside the scroller: still content.
#[test]
fn a_display_none_control_is_content() {
    assert_eq!(below("input", &[], &[("display", "none")]), "violations");
}
