//! Helpers for accessible-name tests: UA-like display styles and one-element name lookups.

use glance_a11y::facts::name::accessible_name;
use glance_a11y::snapshot::{NodeId, Snapshot};

use super::replay::style;
use super::{Builder, ReplayHost, page, with_page};

pub const INLINE: &[&str] = &[
    "span", "a", "img", "abbr", "b", "label", "input", "select", "button", "svg",
];

/// Elements get the UA's display: inline for phrasing elements, block otherwise.
pub fn ua_host(snap: &Snapshot) -> ReplayHost {
    let mut h = ReplayHost::new().with_default_style();
    for n in snap.nodes().filter(|&n| snap.is_element(n)) {
        if INLINE.contains(&snap.tag(n)) {
            h.styles.insert(n.0, style(&[("display", "inline")]));
        }
    }
    h
}

pub fn name_of(build: impl FnOnce(&mut Builder, NodeId) -> NodeId) -> String {
    let (mut b, body) = page(Some("en"));
    let n = build(&mut b, body);
    let snap = b.build();
    with_page(&snap, &mut ua_host(&snap), |p| {
        accessible_name(p, n).unwrap().to_string()
    })
}

pub fn with_text(
    b: &mut Builder,
    parent: NodeId,
    tag: &str,
    attrs: &[(&str, &str)],
    text: &str,
) -> NodeId {
    let n = b.el(Some(parent), tag, attrs);
    b.text(n, text);
    n
}
