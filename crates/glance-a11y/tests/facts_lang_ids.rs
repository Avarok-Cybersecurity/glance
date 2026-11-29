//! The inherited language (docs/spec/concepts-focus-lang.md) and the per-root id index.

mod support;

use glance_a11y::facts::ids::{element_by_id, idrefs};
use glance_a11y::facts::lang::{is_valid_lang, lang_of};
use support::{ReplayHost, page, with_page};

#[test]
fn language_is_inherited_from_the_nearest_declaration() {
    let (mut b, body) = page(Some("en"));
    let p_fr = b.el(Some(body), "p", &[("lang", "fr")]);
    let inner = b.el(Some(p_fr), "span", &[]);
    let text = b.text(inner, "bonjour");
    let unknown = b.el(Some(body), "p", &[("lang", "")]);
    let child = b.el(Some(unknown), "b", &[]);
    let xml = b.el(Some(body), "p", &[("lang", "de"), ("xml:lang", "nl")]);
    let plain = b.el(Some(body), "p", &[]);
    let svg = b.el(Some(body), "svg", &[("lang", "de"), ("xml:lang", "nl")]);
    b.ns(svg, glance_a11y::generated::snapshot_columns::NS_SVG);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new(), |p| {
        assert_eq!(lang_of(p, inner), Some("fr"));
        assert_eq!(lang_of(p, text), Some("fr"));
        assert_eq!(
            lang_of(p, child),
            Some(""),
            "an empty lang stops the search"
        );
        assert_eq!(
            lang_of(p, xml),
            Some("de"),
            "xml:lang does not apply to HTML"
        );
        assert_eq!(
            lang_of(p, svg),
            Some("nl"),
            "xml:lang wins on foreign elements"
        );
        assert_eq!(lang_of(p, plain), Some("en"));
    });
    let (b, body) = page(None);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new(), |p| {
        assert_eq!(lang_of(p, body), None)
    });
    assert!(is_valid_lang("en-US") && !is_valid_lang("xx"));
}

#[test]
fn ids_resolve_per_root_first_in_tree_order() {
    let (mut b, body) = page(Some("en"));
    let first = b.el(Some(body), "span", &[("id", "a")]);
    b.el(Some(body), "span", &[("id", "a")]);
    let second = b.el(Some(body), "span", &[("id", "b")]);
    let host_el = b.el(Some(body), "div", &[]);
    let root = b.shadow(host_el);
    let shadow_a = b.el(
        Some(host_el),
        "span",
        &[("id", "a"), ("aria-labelledby", "b a")],
    );
    b.in_root(shadow_a, root);
    let refs = b.el(Some(body), "div", &[("aria-labelledby", " b  nope a ")]);
    let empty = b.el(Some(body), "div", &[("id", "")]);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new(), |p| {
        assert_eq!(element_by_id(p, 0, "a"), Some(first));
        assert_eq!(element_by_id(p, root, "a"), Some(shadow_a));
        assert_eq!(element_by_id(p, root, "b"), None);
        assert_eq!(element_by_id(p, 0, ""), None);
        assert_eq!(idrefs(p, refs, "aria-labelledby"), vec![second, first]);
        assert_eq!(idrefs(p, shadow_a, "aria-labelledby"), vec![shadow_a]);
        assert_eq!(idrefs(p, empty, "aria-labelledby"), vec![]);
    });
}
