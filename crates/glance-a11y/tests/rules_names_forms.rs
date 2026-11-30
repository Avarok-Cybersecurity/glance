//! input-button-name, link-name, summary-name, label, select-name and
//! form-field-multiple-labels over hand-built snapshots (docs/spec/rules-names-forms-*.md).

mod rule_support;
mod support;

use glance_a11y::generated::snapshot_columns::NS_SVG;
use rule_support::{one_el, run};
use serde_json::{Value, json};
use support::replay::style;

#[test]
fn input_button_name_value_checks() {
    let r = one_el("input-button-name", "input", &[("type", "button")], None);
    assert_eq!(r.result, "failed");
    assert_eq!(r.ids().len(), 8);
    assert_eq!(
        r.check("non-empty-value").data,
        json!({"messageKey": "noAttr"})
    );
    assert_eq!(r.check("non-empty-if-present").data, Value::Null);
    let r = one_el("input-button-name", "input", &[("type", "submit")], None);
    assert_eq!(
        (r.result.as_str(), r.ids()),
        ("passed", vec!["non-empty-if-present"])
    );
    let r = one_el(
        "input-button-name",
        "input",
        &[("type", "reset"), ("value", " ")],
        None,
    );
    assert_eq!(
        r.check("non-empty-if-present").data,
        json!({"messageKey": "has-label"})
    );
    assert_eq!(
        r.check("non-empty-value").data,
        json!({"messageKey": "emptyAttr"})
    );
    let r = one_el(
        "input-button-name",
        "input",
        &[("type", "submit"), ("value", "")],
        None,
    );
    assert_eq!(r.check("non-empty-if-present").data, Value::Null);
    let r = one_el(
        "input-button-name",
        "input",
        &[("type", "button"), ("value", "Go")],
        None,
    );
    assert_eq!(r.ids(), ["non-empty-value"]);
    assert_eq!(
        one_el("input-button-name", "input", &[("type", "BUTTON")], None).result,
        "inapplicable"
    );
    assert_eq!(
        one_el("input-button-name", "input", &[("type", "image")], None).result,
        "inapplicable"
    );
}

#[test]
fn link_name_needs_href_and_flags_tabbable_unnamed_links() {
    let r = one_el("link-name", "a", &[("href", "#")], None);
    assert_eq!(r.result, "failed");
    assert_eq!(r.check("focusable-no-name").group, "none");
    let r = one_el(
        "link-name",
        "a",
        &[("href", "#"), ("role", "none"), ("tabindex", "-1")],
        None,
    );
    assert_eq!(r.result, "failed");
    assert!(r.first().iter().all(|c| c.group == "any"));
    let r = one_el("link-name", "a", &[("href", "#")], Some("Home"));
    assert_eq!(r.ids(), ["has-visible-text", "focusable-no-name"]);
    let svg_link = |attr: &'static str| {
        run("link-name", move |b, body, _| {
            let svg = b.el(Some(body), "svg", &[]);
            b.ns(svg, NS_SVG);
            let a = b.el(Some(svg), "a", &[(attr, "#")]);
            b.ns(a, NS_SVG);
        })
        .result
    };
    assert_eq!(svg_link("href"), "failed");
    assert_eq!(svg_link("xlink:href"), "inapplicable");
    assert_eq!(
        one_el("link-name", "a", &[("name", "x")], None).result,
        "inapplicable"
    );
    assert_eq!(
        one_el(
            "link-name",
            "a",
            &[("href", "#"), ("aria-hidden", "true")],
            None
        )
        .result,
        "inapplicable"
    );
}

#[test]
fn summary_name_only_for_the_first_summary_of_details() {
    let r = run("summary-name", |b, body, _| {
        let d = b.el(Some(body), "details", &[("open", "")]);
        let s = b.el(Some(d), "summary", &[]);
        b.text(s, "A");
        b.el(Some(d), "summary", &[]);
    });
    assert_eq!(r.groups(), ["passes"]);
    assert_eq!(
        one_el("summary-name", "summary", &[], None).result,
        "inapplicable"
    );
    let r = run("summary-name", |b, body, _| {
        let d = b.el(Some(body), "details", &[]);
        b.el(Some(d), "summary", &[("role", "none")]);
    });
    assert_eq!(r.result, "failed");
}

#[test]
fn label_applicability_and_name_sources() {
    let r = one_el("label", "input", &[], None);
    assert_eq!(r.result, "failed");
    assert_eq!(
        r.check("non-empty-placeholder").data,
        json!({"messageKey": "noAttr"})
    );
    for t in ["checkbox", "TEXT", "foo", "file"] {
        assert_eq!(
            one_el("label", "input", &[("type", t)], None).result,
            "failed",
            "{t}"
        );
    }
    for t in ["hidden", "button", "SUBMIT", "reset", "image"] {
        assert_eq!(
            one_el("label", "input", &[("type", t)], None).result,
            "inapplicable",
            "{t}"
        );
    }
    assert_eq!(
        one_el("label", "input", &[("placeholder", "Name")], None).result,
        "passed"
    );
    assert_eq!(one_el("label", "textarea", &[], None).result, "failed");
    let r = one_el("label", "input", &[("role", "none")], None);
    assert_eq!(
        r.check("presentational-role").data,
        json!({"messageKey": "focusable", "role": "textbox"})
    );
}

#[test]
fn label_text_skips_the_control_and_hidden_labels_fail_alone() {
    let r = run("label", |b, body, _| {
        let l = b.el(Some(body), "label", &[]);
        b.text(l, "Qty ");
        let i = b.el(Some(l), "input", &[]);
        b.value(i, "3");
    });
    assert_eq!(
        r.check("implicit-label").data,
        json!({"implicitLabel": "Qty"})
    );
    let hidden = |aria: bool| {
        run("label", move |b, body, h| {
            let attrs: &[(&str, &str)] = if aria {
                &[("for", "i"), ("aria-hidden", "true")]
            } else {
                &[("for", "i")]
            };
            let l = b.el(Some(body), "label", attrs);
            b.text(l, "Name");
            if !aria {
                h.styles.insert(l.0, style(&[("display", "none")]));
            }
            b.el(Some(body), "input", &[("id", "i")]);
        })
    };
    let r = hidden(false);
    assert_eq!(r.ids(), ["hidden-explicit-label"]);
    let r = hidden(true);
    assert_eq!(r.check("explicit-label").data, json!({"explicitLabel": ""}));
    assert!(r.ids().contains(&"hidden-explicit-label"));
}

#[test]
fn select_name_uses_labels_but_not_placeholder() {
    let r = one_el("select-name", "select", &[("placeholder", "Pick")], None);
    assert_eq!(r.result, "failed");
    assert!(!r.ids().contains(&"non-empty-placeholder"));
    let hidden = one_el("select-name", "select", &[("aria-hidden", "true")], None);
    assert_eq!(hidden.result, "inapplicable");
    let r = run("select-name", |b, body, _| {
        let l = b.el(Some(body), "label", &[]);
        b.text(l, "Pick ");
        let s = b.el(Some(l), "select", &[]);
        let o = b.el(Some(s), "option", &[]);
        b.text(o, "a");
        b.select(o);
    });
    assert_eq!(
        r.check("implicit-label").data,
        json!({"implicitLabel": "Pick"})
    );
}

#[test]
fn a_padded_type_is_an_unknown_type_so_a_text_field() {
    for rule in ["label", "form-field-multiple-labels"] {
        let r = one_el(rule, "input", &[("type", " image")], None);
        assert_ne!(r.result, "inapplicable", "{rule}");
    }
    let r = one_el("label", "input", &[("type", "IMAGE")], None);
    assert_eq!(
        r.result, "inapplicable",
        "the type is still read case-insensitively"
    );
}

#[test]
fn a_wrapping_label_records_its_text_off_screen_an_explicit_one_does_not() {
    let r = run("label", |b, body, h| {
        let l = b.el(Some(body), "label", &[]);
        b.text(l, "Name ");
        h.styles.insert(l.0, style(&[("opacity", "0")]));
        b.el(Some(l), "input", &[]);
    });
    assert_eq!(
        r.check("implicit-label").data,
        json!({"implicitLabel": "Name"})
    );
    let r = run("label", |b, body, h| {
        let l = b.el(Some(body), "label", &[("for", "i")]);
        b.text(l, "Name");
        h.styles.insert(l.0, style(&[("opacity", "0")]));
        b.el(Some(body), "input", &[("id", "i")]);
    });
    assert_eq!(r.check("explicit-label").data, Value::Null);
}
