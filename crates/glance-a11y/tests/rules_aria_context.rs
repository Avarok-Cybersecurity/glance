//! aria-required-children, aria-required-parent and the ownership fact over hand-built
//! snapshots (docs/spec/rules-aria-context.md).

mod support;

use glance_a11y::facts::owns::{owned_elements, owner};
use serde_json::{Value, json};
use support::rules::{data, result, run_rule};
use support::{Builder, ReplayHost, page, with_page};

type Attrs = &'static [(&'static str, &'static str)];

/// A container with `attrs` and one child per `kids` entry, each holding the text "a".
fn tree(rule: &str, opts: &[(&str, Value)], attrs: Attrs, kids: &[(&'static str, Attrs)]) -> Value {
    run_rule(rule, opts, |b: &mut Builder, body, _| {
        let c = b.el(Some(body), "div", attrs);
        for (tag, a) in kids {
            let k = b.el(Some(c), tag, a);
            b.text(k, "a");
        }
    })
}

const C: &str = "aria-required-children";
const LIST: Attrs = &[("role", "list")];
const ITEM: (&str, Attrs) = ("div", &[("role", "listitem")]);

#[test]
fn required_children_outcomes() {
    assert_eq!(result(&tree(C, &[], LIST, &[ITEM])), "passed");
    let r = tree(C, &[], LIST, &[("div", &[])]);
    assert_eq!(
        (result(&r), data(&r, C)),
        ("failed", Some(json!(["listitem"])))
    );
    assert_eq!(result(&tree(C, &[], LIST, &[])), "cantTell");
    let off = [(C, json!({"reviewEmpty": []}))];
    assert_eq!(result(&tree(C, &off, LIST, &[])), "failed");
    let busy = tree(C, &[], &[("role", "list"), ("aria-busy", "true")], &[]);
    assert_eq!(data(&busy, C), Some(json!({"messageKey": "aria-busy"})));
    assert_eq!(
        result(&tree(C, &[], &[("role", "list foo")], &[])),
        "inapplicable"
    );
    let group = tree(
        C,
        &[],
        &[("role", "tree")],
        &[("div", &[("role", "group")])],
    );
    assert_eq!(
        result(&group),
        "failed",
        "a group's text is content, and it owns no treeitem"
    );
}

#[test]
fn unallowed_descriptors() {
    let values = |kids: &[(&'static str, Attrs)]| data(&tree(C, &[], LIST, kids), C).unwrap();
    let v = values(&[ITEM, ("button", &[]), ("div", &[("tabindex", "0")])]);
    assert_eq!(
        v,
        json!({"messageKey": "unallowed", "values": "button, div[tabindex]"})
    );
    let v = values(&[ITEM, ("div", &[("tabindex", "-1"), ("aria-label", "x")])]);
    assert_eq!(v["values"], "div[aria-label]");
    let v = values(&[ITEM, ("div", &[("role", "none"), ("tabindex", "0")])]);
    assert_eq!(
        v,
        json!({"messageKey": "unallowedPresentational", "values": "[tabindex]"})
    );
    let v = values(&[
        ITEM,
        ("div", &[("role", "none"), ("tabindex", "0")]),
        ("button", &[]),
    ]);
    assert_eq!(v["values"], "[role=none][tabindex], button");
    let opt: (&str, Attrs) = ("span", &[("role", "option")]);
    let v = values(&[opt, ("button", &[]), opt, ("button", &[])]);
    assert_eq!(
        v["values"], "[role=option], button",
        "each descriptor once, in first-seen order (ACT bc4a75 failed 6, 8, 9)"
    );
    assert_eq!(
        result(&tree(
            C,
            &[],
            LIST,
            &[ITEM, ("div", &[("role", "button listitem")])]
        )),
        "passed"
    );
    let dpub = tree(C, &[], LIST, &[("div", &[("role", "doc-example")])]);
    assert_eq!(
        data(&dpub, C),
        Some(json!(["listitem"])),
        "DPUB roles are ignored"
    );
}

const P: &str = "aria-required-parent";

#[test]
fn required_parent_walk() {
    assert_eq!(result(&tree(P, &[], LIST, &[ITEM])), "passed");
    assert_eq!(
        result(&tree(P, &[], &[("role", "LIST")], &[ITEM])),
        "passed"
    );
    assert_eq!(
        data(&tree(P, &[], &[("role", "list foo")], &[ITEM]), P),
        Some(json!(["list"]))
    );
    let menu = tree(
        P,
        &[],
        &[("role", "group")],
        &[("div", &[("role", "menuitem")])],
    );
    assert_eq!(data(&menu, P), Some(json!(["menu", "menubar"])));
    let r = run_rule(P, &[], |b, body, _| {
        let t = b.el(Some(body), "div", &[("role", "tree")]);
        let outer = b.el(Some(t), "div", &[("role", "treeitem")]);
        let g = b.el(Some(outer), "div", &[("role", "group")]);
        let g2 = b.el(Some(g), "div", &[("role", "group")]);
        b.el(Some(g2), "div", &[("role", "treeitem")]);
    });
    assert_eq!(result(&r), "passed");
    let r = run_rule(P, &[(P, json!({"ownGroupRoles": []}))], |b, body, _| {
        let t = b.el(Some(body), "div", &[("role", "tree")]);
        let outer = b.el(Some(t), "div", &[("role", "treeitem")]);
        let g = b.el(Some(outer), "div", &[("role", "group")]);
        b.el(Some(g), "div", &[("role", "treeitem")]);
    });
    assert_eq!(result(&r), "failed");
}

#[test]
fn ownership_follows_aria_owns_and_skips_generic_and_hidden() {
    let (mut b, body) = page(Some("en"));
    let list = b.el(Some(body), "div", &[("role", "list"), ("aria-owns", "far")]);
    let wrap = b.el(Some(list), "div", &[]);
    let item = b.el(Some(wrap), "div", &[("role", "listitem")]);
    b.el(
        Some(list),
        "div",
        &[("role", "listitem"), ("aria-hidden", "true")],
    );
    let far = b.el(Some(body), "button", &[("id", "far")]);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    with_page(&snap, &mut host, |p| {
        assert_eq!(owned_elements(p, list).unwrap(), vec![item, far]);
        assert_eq!(owner(p, far), Some(list));
        assert_eq!(owner(p, item), Some(wrap));
    });
}
