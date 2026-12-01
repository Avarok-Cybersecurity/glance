//! ARIA semantics from a custom element's exposed ElementInternals
//! (docs/spec/integration-fixtures.md §6(a), api-frames.md § externalAPIs): the snapshot rows,
//! the role fact and each rule of the table, over hand-built snapshots.

mod support;

use glance_a11y::aria::is_custom_element_name;
use glance_a11y::facts::roles::{implicit_role, internal_role, role};
use serde_json::json;
use support::rule_pages::check_page;
use support::{ReplayHost, page, with_page};

type Pairs = &'static [(&'static str, &'static str)];

/// `(role, implicit role)` of one element with `attrs` and exposed `internals`.
fn roles_of(
    tag: &str,
    attrs: Pairs,
    internals: Pairs,
) -> (Option<&'static str>, Option<&'static str>) {
    let (mut b, body) = page(Some("en"));
    let n = b.el(Some(body), tag, attrs);
    b.internals(n, internals);
    let snap = b.build();
    with_page(&snap, &mut ReplayHost::new().with_default_style(), |p| {
        (role(p, n).unwrap(), implicit_role(p, n).unwrap())
    })
}

#[test]
fn internals_role_is_the_implicit_role() {
    assert_eq!(
        roles_of("x-item", &[], &[("role", "listitem")]),
        (Some("listitem"), Some("listitem"))
    );
    assert_eq!(
        roles_of("x-item", &[], &[("role", " Button ")]).0,
        Some("button")
    );
    assert_eq!(
        roles_of("x-item", &[("role", "link")], &[("role", "button")]),
        (Some("link"), Some("button"))
    );
    assert_eq!(
        roles_of("x-item", &[], &[("role", "widget")]).0,
        None,
        "abstract roles are not usable"
    );
    assert_eq!(roles_of("x-item", &[], &[]).0, None);
    assert_eq!(
        roles_of("ul", &[], &[("role", "menu")]).0,
        Some("list"),
        "a native role comes first"
    );
    assert_eq!(roles_of("x-item", &[], &[("aria-label", "x")]).0, None);
}

#[test]
fn snapshot_reads_internals_per_element() {
    let (mut b, body) = page(Some("en"));
    let a = b.el(Some(body), "x-a", &[("aria-expanded", "true")]);
    let c = b.el(Some(body), "x-c", &[]);
    b.internals(
        a,
        &[
            ("role", "combobox"),
            ("aria-expanded", "false"),
            ("aria-level", "4"),
        ],
    );
    b.internals(c, &[("aria-checked", "mixed")]);
    let snap = b.build();
    assert_eq!(snap.internal(a, "aria-level"), Some("4"));
    assert_eq!(
        snap.aria_value(a, "aria-expanded"),
        Some("true"),
        "the attribute wins"
    );
    assert_eq!(snap.aria_value(c, "aria-checked"), Some("mixed"));
    assert_eq!(snap.aria_value(body, "aria-checked"), None);
    assert_eq!(snap.internals(c).count(), 1);
    with_page(&snap, &mut ReplayHost::new().with_default_style(), |p| {
        assert_eq!(internal_role(p, a), Some("combobox"));
        assert_eq!(internal_role(p, c), None);
    });
}

#[test]
fn custom_element_names() {
    for ok in ["x-a", "li-uinternals", "my-el.2_x", "a-\u{e9}"] {
        assert!(is_custom_element_name(ok), "{ok}");
    }
    for bad in [
        "div",
        "-x",
        "X-a",
        "1-a",
        "font-face",
        "annotation-xml",
        "x-A",
        "x a-b",
        "",
    ] {
        assert!(!is_custom_element_name(bad), "{bad}");
    }
}

/// The outcome of `rule` and each node's group over `<body>` filled by `build`.
fn groups(
    rule: &str,
    build: impl FnOnce(&mut support::Builder, glance_a11y::snapshot::NodeId),
) -> (String, Vec<String>) {
    let (r, nodes) = check_page(rule, |b, body, _| build(b, body));
    (r, nodes.into_iter().map(|n| n.group).collect())
}

#[test]
fn list_and_listitem_take_internals_roles() {
    let list = groups("list", |b, body| {
        let ul = b.el(Some(body), "ul", &[]);
        let li = b.el(Some(ul), "x-li", &[]);
        b.internals(li, &[("role", "listitem")]);
        b.text(li, "a");
    });
    assert_eq!(list.0, "passed");
    let bare = groups("list", |b, body| {
        let ul = b.el(Some(body), "ul", &[]);
        let li = b.el(Some(ul), "x-li", &[]);
        b.text(li, "a");
    });
    assert_eq!(
        bare.0, "failed",
        "without internals the child is not a list item"
    );
    let item = groups("listitem", |b, body| {
        let l = b.el(Some(body), "x-list", &[]);
        b.internals(l, &[("role", "list")]);
        let li = b.el(Some(l), "li", &[]);
        b.text(li, "a");
    });
    assert_eq!(item.0, "passed");
    let orphan = groups("listitem", |b, body| {
        let l = b.el(Some(body), "x-list", &[]);
        let li = b.el(Some(l), "li", &[]);
        b.text(li, "a");
    });
    assert_eq!(orphan.0, "failed");
}

#[test]
fn context_rules_judge_only_role_attributes() {
    let parent = groups("aria-required-parent", |b, body| {
        let m = b.el(Some(body), "x-menu", &[]);
        b.internals(m, &[("role", "menu")]);
        let i = b.el(Some(m), "div", &[("role", "menuitem")]);
        b.text(i, "a");
        let orphan = b.el(Some(body), "x-item", &[]);
        b.internals(orphan, &[("role", "menuitem")]);
        b.text(orphan, "a");
    });
    assert_eq!(parent, ("passed".into(), vec!["passes".into()]));
    let children = groups("aria-required-children", |b, body| {
        let m = b.el(Some(body), "div", &[("role", "menu")]);
        let i = b.el(Some(m), "x-item", &[]);
        b.internals(i, &[("role", "menuitem")]);
        b.text(i, "a");
        let empty = b.el(Some(body), "x-menu", &[]);
        b.internals(empty, &[("role", "menu")]);
    });
    assert_eq!(children, ("passed".into(), vec!["passes".into()]));
}

#[test]
fn required_attr_reads_internals_states() {
    let r = groups("aria-required-attr", |b, body| {
        let c = b.el(Some(body), "x-checked", &[("role", "checkbox")]);
        b.internals(c, &[("aria-checked", "true")]);
        b.text(c, "a");
        let only = b.el(Some(body), "x-checkbox", &[]);
        b.internals(only, &[("role", "checkbox")]);
        b.text(only, "b");
    });
    assert_eq!(r, ("passed".into(), vec!["passes".into()]));
    let collapsed = groups("aria-required-attr", |b, body| {
        let c = b.el(Some(body), "x-c", &[("role", "combobox")]);
        b.internals(c, &[("aria-expanded", "false")]);
    });
    assert_eq!(
        collapsed.0, "passed",
        "a collapsed combobox needs no aria-controls"
    );
}

#[test]
fn valid_attr_value_reads_internals_expanded() {
    let r = groups("aria-valid-attr-value", |b, body| {
        let c = b.el(
            Some(body),
            "x-c",
            &[("role", "combobox"), ("aria-controls", "nowhere")],
        );
        b.internals(c, &[("aria-expanded", "false")]);
        b.text(c, "a");
    });
    assert_eq!(r, ("passed".into(), vec!["passes".into()]));
}

#[test]
fn allowed_attr_uses_the_internals_role() {
    let (r, nodes) = check_page("aria-allowed-attr", |b, body, _| {
        for (attr, value) in [("aria-pressed", "true"), ("aria-checked", "true")] {
            let x = b.el(Some(body), "x-button", &[(attr, value)]);
            b.internals(x, &[("role", "button")]);
            b.text(x, "a");
        }
    });
    assert_eq!(r, "failed");
    let g: Vec<&str> = nodes.iter().map(|n| n.group.as_str()).collect();
    assert_eq!(g, ["passes", "violations"]);
}

#[test]
fn custom_element_without_a_role_needs_review() {
    let (r, nodes) = check_page("aria-allowed-attr", |b, body, _| {
        let x = b.el(Some(body), "x-plain", &[("aria-pressed", "true")]);
        b.text(x, "a");
    });
    assert_eq!(r, "cantTell");
    assert_eq!(
        nodes[0].data("aria-allowed-attr"),
        json!({"values": ["aria-pressed=\"true\""]})
    );
    let groups_of = |tag: &'static str, attrs: Pairs| {
        groups("aria-allowed-attr", move |b, body| {
            let x = b.el(Some(body), tag, attrs);
            b.text(x, "a");
        })
        .1
    };
    assert_eq!(
        groups_of("div", &[("aria-pressed", "true")]),
        ["violations"]
    );
    assert_eq!(
        groups_of("x-def", &[("role", "link"), ("aria-pressed", "true")]),
        ["violations"]
    );
    assert_eq!(groups_of("x-def", &[("aria-label", "e")]), ["passes"]);
}
