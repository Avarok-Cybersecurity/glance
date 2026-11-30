//! Where an element sits, or which role it declares, changes what four rules read: a widget
//! ancestor, a presentational role restored by a conflict, a combobox's popup, a DPUB role
//! (differential cases aria-prohibited-attr/51-82, aria-required-attr/51-53,
//! aria-input-field-name/50-63, nested-interactive/50-61).

mod support;

use support::rules::{all_nodes, result, run_rule};

#[test]
fn naming_is_not_prohibited_inside_a_widget() {
    let in_parent = |tag: &'static str, attrs: &'static [(&'static str, &'static str)]| {
        let r = run_rule("aria-prohibited-attr", &[], |b, body, _| {
            let p = b.el(Some(body), tag, attrs);
            let s = b.el(Some(p), "span", &[("aria-label", "q")]);
            b.text(s, "b");
        });
        result(&r).to_owned()
    };
    assert_eq!(in_parent("button", &[]), "passed");
    assert_eq!(
        in_parent("div", &[("role", "listbox"), ("aria-label", "l")]),
        "passed"
    );
    assert_eq!(in_parent("h2", &[]), "cantTell");
    assert_eq!(in_parent("div", &[("role", "separator")]), "cantTell");
    let own = |tag: &'static str| {
        let r = run_rule("aria-prohibited-attr", &[], |b, body, _| {
            let c = b.el(Some(body), tag, &[("role", "none"), ("aria-label", "x")]);
            b.text(c, "a");
        });
        result(&r).to_owned()
    };
    assert_eq!(
        own("textarea"),
        "failed",
        "a textarea's text is not content"
    );
    assert_eq!(own("span"), "cantTell");
}

#[test]
fn a_presentational_role_requires_nothing() {
    let select = |role: &'static str| {
        let r = run_rule("aria-required-attr", &[], |b, body, _| {
            let s = b.el(Some(body), "select", &[("role", role)]);
            b.el(Some(s), "option", &[]);
        });
        result(&r).to_owned()
    };
    assert_eq!(select("none"), "passed");
    assert_eq!(select("combobox"), "failed");
}

#[test]
fn a_combobox_popup_needs_no_name_of_its_own() {
    let listboxes = |controlled_by: &'static str| {
        let r = run_rule("aria-input-field-name", &[], |b, body, _| {
            b.el(
                Some(body),
                "div",
                &[
                    ("role", controlled_by),
                    ("aria-controls", "l"),
                    ("aria-label", "c"),
                ],
            );
            b.el(Some(body), "div", &[("role", "listbox"), ("id", "l")]);
        });
        (all_nodes(&r).len(), result(&r).to_owned())
    };
    assert_eq!(
        listboxes("combobox"),
        (1, "passed".to_owned()),
        "only the combobox"
    );
    assert_eq!(
        listboxes("button"),
        (1, "failed".to_owned()),
        "only the listbox"
    );
    let inside = run_rule("aria-input-field-name", &[], |b, body, _| {
        let c = b.el(
            Some(body),
            "div",
            &[("role", "combobox"), ("aria-label", "c")],
        );
        let w = b.el(Some(c), "div", &[]);
        b.el(Some(w), "div", &[("role", "listbox")]);
    });
    assert_eq!(result(&inside), "passed");
    let alone = run_rule("aria-input-field-name", &[], |b, body, _| {
        b.el(Some(body), "div", &[("role", "listbox")]);
    });
    assert_eq!(result(&alone), "failed");
}

#[test]
fn nested_interactive_reads_the_native_role_under_dpub() {
    let applies = |tag: &'static str, attrs: &'static [(&'static str, &'static str)]| {
        let r = run_rule("nested-interactive", &[], |b, body, _| {
            b.el(Some(body), tag, attrs);
        });
        result(&r) != "inapplicable"
    };
    assert!(applies("img", &[("src", "x.png"), ("role", "doc-noteref")]));
    assert!(!applies("div", &[("role", "doc-pagebreak")]));
    assert!(applies("hr", &[("role", "doc-pagebreak")]));
    assert!(applies("div", &[("role", "img")]));
}
