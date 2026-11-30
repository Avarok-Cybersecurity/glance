//! Text that inherits its language from an element (facts::lang::has_own_language_text), the
//! fact valid-lang judges an element's own text by (differential valid-lang/16-25).

mod support;

use glance_a11y::facts::lang::has_own_language_text;
use glance_a11y::snapshot::NodeId;
use support::replay::style;
use support::{Builder, ReplayHost, page, with_page};

/// `<div lang=xyz><child attrs>words</child></div>`, the child given `child_style`.
fn own_text(child: &str, attrs: &[(&str, &str)], child_style: &[(&str, &str)]) -> bool {
    let (mut b, body): (Builder, NodeId) = page(Some("en"));
    let div = b.el(Some(body), "div", &[("lang", "xyz")]);
    let c = b.el(Some(div), child, attrs);
    if child != "img" {
        b.text(c, "Some words");
    }
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    host.styles.insert(c.0, style(child_style));
    with_page(&snap, &mut host, |p| has_own_language_text(p, div).unwrap())
}

#[test]
fn text_hidden_only_from_assistive_technology_counts() {
    assert!(own_text("p", &[("aria-hidden", "true")], &[]));
    assert!(own_text("span", &[], &[("position", "absolute")]));
}

#[test]
fn text_hidden_for_everyone_does_not() {
    assert!(!own_text("span", &[], &[("display", "none")]));
    assert!(!own_text("span", &[], &[("visibility", "hidden")]));
}

#[test]
fn a_descendant_with_its_own_lang_takes_the_text() {
    assert!(!own_text("div", &[("lang", "en")], &[]));
    assert!(!own_text("span", &[("lang", " ")], &[]));
    assert!(!own_text("span", &[("lang", "abc")], &[]));
    assert!(own_text("span", &[("lang", "")], &[]));
    assert!(own_text("span", &[("xml:lang", "en")], &[]));
}

#[test]
fn an_image_alt_is_text() {
    assert!(own_text("img", &[("alt", "Pic")], &[]));
    assert!(!own_text("img", &[("alt", " ")], &[]));
}
