//! Property tests (docs/design/04-proof.md 4.4) over generated snapshots: the accessible name
//! does not depend on attribute order, and hiddenness is monotone down the tree.
mod support;

use glance_a11y::facts::at::is_hidden_for_at;
use glance_a11y::facts::name::accessible_name;
use glance_a11y::facts::visibility::is_hidden_for_everyone;
use glance_a11y::snapshot::NodeId;
use proptest::prelude::*;
use proptest::sample::subsequence;
use support::replay::style;
use support::text::ua_host;
use support::{ReplayHost, page, with_page};

/// The element under test, and the attributes it may carry (each at most once).
const TARGETS: &[(&str, &[(&str, &str)])] = &[
    ("button", &[]),
    ("a", &[("href", "#")]),
    ("div", &[("role", "button")]),
    ("input", &[("type", "text")]),
    ("input", &[("type", "button")]),
    ("img", &[("src", "x.png")]),
    ("select", &[]),
];
const POOL: &[(&str, &str)] = &[
    ("aria-label", "Labelled"),
    ("aria-labelledby", "l2 l1"),
    ("title", "Titled"),
    ("id", "t"),
    ("alt", "Alt text"),
    ("value", "Value"),
    ("placeholder", "Placeholder"),
    ("class", "c"),
    ("data-x", "y"),
    ("aria-describedby", "l1"),
    ("lang", "en"),
];

/// The name of the target built with `attrs` in that order, beside two labelling spans and a
/// `<label for=t>`.
fn name_with(target: usize, attrs: &[(&str, &str)], text: bool) -> String {
    let (mut b, body) = page(Some("en"));
    for (id, words) in [("l1", "First"), ("l2", "Second")] {
        let s = b.el(Some(body), "span", &[("id", id)]);
        b.text(s, words);
    }
    let label = b.el(Some(body), "label", &[("for", "t")]);
    b.text(label, "From label");
    let (tag, base) = TARGETS[target];
    let all: Vec<(&str, &str)> = base.iter().chain(attrs).copied().collect();
    let n = b.el(Some(body), tag, &all);
    if text {
        b.text(n, "Content");
    }
    let snap = b.build();
    with_page(&snap, &mut ua_host(&snap), |p| {
        accessible_name(p, n).unwrap().to_string()
    })
}

/// One generated element: its parent (an earlier element, or the body when None) and the
/// hiding features it sets on itself.
#[derive(Clone, Debug)]
struct Node {
    parent: Option<prop::sample::Index>,
    aria_hidden: Option<bool>,
    display_none: bool,
    visibility_hidden: bool,
    content_hidden: bool,
    inert: bool,
}

fn node() -> impl Strategy<Value = Node> {
    (
        proptest::option::weighted(0.8, any::<prop::sample::Index>()),
        proptest::option::of(any::<bool>()),
        prop::bool::weighted(0.15),
        prop::bool::weighted(0.15),
        prop::bool::weighted(0.1),
        prop::bool::weighted(0.1),
    )
        .prop_map(
            |(parent, aria_hidden, display_none, visibility_hidden, content_hidden, inert)| Node {
                parent,
                aria_hidden,
                display_none,
                visibility_hidden,
                content_hidden,
                inert,
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn accessible_name_is_stable_under_attribute_reordering(
        target in 0..TARGETS.len(),
        chosen in subsequence(POOL, 0..=POOL.len()).prop_shuffle(),
        text in any::<bool>(),
    ) {
        let mut sorted = chosen.clone();
        sorted.sort();
        prop_assert_eq!(name_with(target, &chosen, text), name_with(target, &sorted, text));
    }

    /// When an element is hidden for everyone or from assistive technology, so is everything
    /// below it. Visibility is generated as computed values are: inherited, and never set back
    /// to visible (which a descendant may do, and then it is rightly not hidden).
    #[test]
    fn hiddenness_is_monotone_down_the_tree(nodes in prop::collection::vec(node(), 1..24)) {
        let (mut b, body) = page(Some("en"));
        let mut ids: Vec<NodeId> = Vec::new();
        let mut hidden_vis: Vec<bool> = Vec::new();
        let mut host = ReplayHost::new().with_default_style();
        for (i, g) in nodes.iter().enumerate() {
            let parent = g.parent.filter(|_| i > 0).map(|ix| ix.index(i));
            let mut attrs: Vec<(&str, &str)> = Vec::new();
            if let Some(h) = g.aria_hidden {
                attrs.push(("aria-hidden", if h { "true" } else { "false" }));
            }
            if g.inert {
                attrs.push(("inert", ""));
            }
            let n = b.el(Some(parent.map_or(body, |p| ids[p])), "div", &attrs);
            b.text(n, "x");
            let vis = g.visibility_hidden || parent.is_some_and(|p| hidden_vis[p]);
            let mut s: Vec<(&str, &str)> = Vec::new();
            if g.display_none { s.push(("display", "none")); }
            if vis { s.push(("visibility", "hidden")); }
            if g.content_hidden { s.push(("content-visibility", "hidden")); }
            host.styles.insert(n.0, style(&s));
            ids.push(n);
            hidden_vis.push(vis);
        }
        let snap = b.build();
        with_page(&snap, &mut host, |p| -> Result<(), TestCaseError> {
            for n in snap.nodes().filter(|&n| n.0 > body.0) {
                let Some(parent) = snap.parent(n) else { continue };
                if parent == body { continue; }
                for (label, f) in [
                    ("hidden for everyone", is_hidden_for_everyone as fn(_, _) -> _),
                    ("hidden for AT", is_hidden_for_at),
                ] {
                    if f(p, parent).unwrap() {
                        prop_assert!(f(p, n).unwrap(), "{label}: node {} under {}", n.0, parent.0);
                    }
                }
            }
            Ok(())
        })?;
    }
}
