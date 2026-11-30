//! The seven ARIA widget name rules over hand-built snapshots (docs/spec/rules-aria-names.md).

mod rule_support;
mod support;

use rule_support::{one_el, run};
use serde_json::json;

#[test]
fn command_name_selects_exact_roles_and_skips_native_elements() {
    let r = one_el("aria-command-name", "div", &[("role", "button")], None);
    assert_eq!(r.result, "failed");
    assert_eq!(
        r.ids(),
        [
            "has-visible-text",
            "aria-label",
            "aria-labelledby",
            "non-empty-title"
        ]
    );
    assert_eq!(
        r.check("non-empty-title").data,
        json!({"messageKey": "noAttr"})
    );
    assert_eq!(
        one_el("aria-command-name", "div", &[("role", "link")], Some("Go")).ids(),
        ["has-visible-text"]
    );
    for role in ["BUTTON", "foo button", "menuitemcheckbox"] {
        let r = one_el("aria-command-name", "div", &[("role", role)], None);
        assert_eq!(r.result, "inapplicable", "{role}");
    }
    for (tag, attrs) in [
        ("button", &[("role", "button")][..]),
        ("a", &[("role", "link"), ("href", "#")][..]),
        ("img", &[("role", "button")][..]),
        ("summary", &[("role", "button")][..]),
        ("input", &[("role", "button")][..]),
    ] {
        assert_eq!(
            one_el("aria-command-name", tag, attrs, None).result,
            "inapplicable",
            "{tag}"
        );
    }
    let a = one_el("aria-command-name", "a", &[("role", "link")], None);
    assert_eq!(a.result, "failed");
}

#[test]
fn command_name_ignores_aria_hidden_and_reads_labelledby() {
    let r = run("aria-command-name", |b, body, _| {
        let d = b.el(Some(body), "div", &[("aria-hidden", "true")]);
        b.el(Some(d), "div", &[("role", "button")]);
    });
    assert_eq!(r.result, "inapplicable");
    let r = run("aria-command-name", |b, body, _| {
        b.el(
            Some(body),
            "div",
            &[("role", "button"), ("aria-labelledby", "l")],
        );
        let l = b.el(Some(body), "span", &[("id", "l")]);
        b.text(l, "Go");
    });
    assert_eq!(
        (r.result.as_str(), r.ids()),
        ("passed", vec!["aria-labelledby"])
    );
}

#[test]
fn input_field_name_is_not_named_by_content_or_label() {
    let r = one_el(
        "aria-input-field-name",
        "div",
        &[("role", "textbox")],
        Some("hello"),
    );
    assert_eq!(r.result, "failed");
    assert_eq!(
        r.ids(),
        ["aria-label", "aria-labelledby", "non-empty-title"]
    );
    let r = one_el(
        "aria-input-field-name",
        "div",
        &[("role", "textbox"), ("aria-label", "Name")],
        None,
    );
    assert_eq!(r.result, "passed");
    assert_eq!(r.check("no-implicit-explicit-label").data, json!("textbox"));
    let labelled = |label_text: &'static str| {
        run("aria-input-field-name", move |b, body, _| {
            let l = b.el(Some(body), "label", &[("for", "t")]);
            b.text(l, label_text);
            b.el(
                Some(body),
                "div",
                &[("id", "t"), ("role", "textbox"), ("aria-label", "Other")],
            );
        })
    };
    let r = labelled("Name");
    assert_eq!(r.result, "cantTell");
    assert_eq!(r.ids(), ["no-implicit-explicit-label"]);
    assert_eq!(labelled(" ").result, "passed");
}

#[test]
fn input_field_name_leaves_out_the_aria_1_0_combobox() {
    let r = run("aria-input-field-name", |b, body, _| {
        let c = b.el(Some(body), "div", &[("role", "combobox")]);
        b.el(Some(c), "input", &[("type", "checkbox")]);
    });
    assert_eq!(r.result, "inapplicable");
    let r = run("aria-input-field-name", |b, body, _| {
        let c = b.el(
            Some(body),
            "div",
            &[("role", "combobox"), ("aria-label", "Pick")],
        );
        b.el(Some(c), "div", &[("role", "textbox")]);
    });
    assert_eq!(r.groups(), ["passes", "violations"]);
}

#[test]
fn toggle_field_name_reviews_a_wrapping_label() {
    let r = one_el(
        "aria-toggle-field-name",
        "div",
        &[("role", "checkbox")],
        Some("Agree"),
    );
    assert_eq!(r.result, "passed");
    assert_eq!(
        r.check("no-implicit-explicit-label").data,
        json!("checkbox")
    );
    let r = run("aria-toggle-field-name", |b, body, _| {
        let l = b.el(Some(body), "label", &[]);
        b.text(l, "Agree ");
        let s = b.el(Some(l), "span", &[("role", "checkbox")]);
        b.text(s, "x");
    });
    assert_eq!(r.result, "cantTell");
    assert_eq!(
        one_el(
            "aria-toggle-field-name",
            "div",
            &[("role", "treeitem")],
            None
        )
        .result,
        "inapplicable"
    );
}

#[test]
fn meter_progressbar_tooltip_and_tab_names() {
    let meter = one_el("aria-meter-name", "div", &[("role", "meter")], Some("Fuel"));
    assert_eq!(meter.result, "failed");
    assert_eq!(
        meter.ids(),
        ["aria-label", "aria-labelledby", "non-empty-title"]
    );
    assert_eq!(
        one_el("aria-meter-name", "meter", &[], None).result,
        "inapplicable"
    );
    let p = one_el(
        "aria-progressbar-name",
        "progress",
        &[("role", "progressbar")],
        None,
    );
    assert_eq!(p.result, "failed");
    assert_eq!(
        one_el(
            "aria-progressbar-name",
            "div",
            &[("role", "progressbar"), ("title", "Load")],
            None
        )
        .result,
        "passed"
    );
    let t = one_el(
        "aria-tooltip-name",
        "div",
        &[("role", "tooltip"), ("title", "  ")],
        None,
    );
    assert_eq!(
        t.check("non-empty-title").data,
        json!({"messageKey": "emptyAttr"})
    );
    assert_eq!(
        one_el(
            "aria-tooltip-name",
            "div",
            &[("role", "tooltip")],
            Some("Help")
        )
        .ids(),
        ["has-visible-text"]
    );
    assert_eq!(
        one_el("aria-tab-name", "div", &[("role", "tab")], None).result,
        "failed"
    );
    assert_eq!(
        one_el("aria-tab-name", "button", &[("role", "tab")], None).result,
        "inapplicable"
    );
}
