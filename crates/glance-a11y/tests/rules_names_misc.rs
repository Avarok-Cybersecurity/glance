//! autocomplete-valid, label-content-name-mismatch and nested-interactive over hand-built
//! snapshots (docs/spec/rules-names-forms-misc.md).

mod rule_support;
mod support;

use glance_a11y::RunOptions;
use rule_support::{one_el, run};
use serde_json::{Value, json};
use support::{ReplayHost, page};

fn autocomplete(value: &str) -> String {
    one_el(
        "autocomplete-valid",
        "input",
        &[("autocomplete", value)],
        None,
    )
    .result
}

#[test]
fn autocomplete_valid_outcomes() {
    assert_eq!(autocomplete("HOME EMAIL"), "passed");
    assert_eq!(autocomplete("none"), "passed");
    assert_eq!(autocomplete("on email"), "failed");
    assert_eq!(autocomplete("section-x text"), "cantTell");
    assert_eq!(autocomplete("  "), "inapplicable");
    for attrs in [
        &[("autocomplete", "foo"), ("disabled", "")][..],
        &[("autocomplete", "foo"), ("aria-disabled", "TRUE")][..],
        &[("autocomplete", "foo"), ("type", "Submit")][..],
    ] {
        assert_eq!(
            one_el("autocomplete-valid", "input", attrs, None).result,
            "inapplicable"
        );
    }
    assert_eq!(
        one_el(
            "autocomplete-valid",
            "div",
            &[("autocomplete", "email")],
            None
        )
        .result,
        "inapplicable"
    );
}

/// Runs autocomplete-valid on `value` with configured check options.
fn configured(value: &str, options: Value) -> Result<String, String> {
    let (mut b, body) = page(Some("en"));
    b.el(Some(body), "input", &[("autocomplete", value)]);
    let snap = b.build();
    let mut host = ReplayHost::new().with_default_style();
    let mut opts = RunOptions::for_rules(&["autocomplete-valid"]).unwrap();
    opts.checks.get_mut("autocomplete-valid").unwrap().options = options;
    let out = glance_a11y::run(&snap, &mut host, &opts).unwrap();
    let json: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
    let r = &json["rules"][0];
    match r.get("error") {
        Some(e) => Err(e["message"].as_str().unwrap().to_string()),
        None => Ok(r["result"].as_str().unwrap().to_string()),
    }
}

#[test]
fn autocomplete_options_replace_the_defaults() {
    assert_eq!(
        configured("text", json!({"ignoredValues": []})).unwrap(),
        "failed"
    );
    assert_eq!(
        configured("none", json!({"ignoredValues": []})).unwrap(),
        "failed"
    );
    assert_eq!(
        configured("nope", json!({"stateTerms": ["nope"]})).unwrap(),
        "passed"
    );
    assert!(
        configured("email", json!({"stateTerms": 5}))
            .unwrap_err()
            .contains("invalid options")
    );
    assert!(configured("email", json!(null)).is_err());
}

fn mismatch(label: &str, text: &str) -> (String, Value) {
    let r = one_el(
        "label-content-name-mismatch",
        "button",
        &[("aria-label", label)],
        Some(text),
    );
    let data = r.nodes.first().map_or(Value::Null, |n| n.1[0].data.clone());
    (r.result, data)
}

#[test]
fn label_content_name_mismatch_outcomes() {
    assert_eq!(mismatch("Save file", "Save").0, "passed");
    assert_eq!(mismatch("SAVE, file", "save").0, "passed");
    assert_eq!(mismatch("Store", "Save").0, "failed");
    assert_eq!(mismatch("file save", "save file").0, "failed");
    assert_eq!(mismatch("Buy now", "Buy now (2 left)").0, "passed");
    assert_eq!(mismatch("Close", "X").0, "cantTell");
    assert_eq!(mismatch("Next", "\u{2192}").0, "cantTell");
    // A single ASCII digit is judged like any word (ACT 2ee8b8 failed 15); other one-character
    // digits (U+0663, superscript two) stay incomplete.
    assert_eq!(mismatch("1a", "1").0, "failed");
    assert_eq!(mismatch("7 items", "7").0, "passed");
    assert_eq!(mismatch("x", "\u{663}").0, "cantTell");
    assert_eq!(mismatch("x", "\u{b2}").0, "cantTell");
    assert_eq!(mismatch("ABC", "\u{ff21}\u{ff22}\u{ff23}").0, "cantTell");
    assert_eq!(mismatch("Cafe", "Caf\u{e9}").0, "passed");
    assert_eq!(mismatch("", "Save").0, "inapplicable");
    let r = one_el(
        "label-content-name-mismatch",
        "div",
        &[("role", "checkbox"), ("aria-label", "Yes")],
        Some("Agree"),
    );
    assert_eq!(
        (r.result.as_str(), r.first()[0].data.clone()),
        ("cantTell", json!({"messageKey": "valueText"}))
    );
    let region = one_el(
        "label-content-name-mismatch",
        "div",
        &[("role", "region"), ("aria-label", "x")],
        Some("y"),
    );
    assert_eq!(region.result, "inapplicable");
}

#[test]
fn nested_interactive_offenders() {
    let r = run("nested-interactive", |b, body, _| {
        let btn = b.el(Some(body), "button", &[]);
        b.text(btn, "a ");
        let a = b.el(Some(btn), "a", &[("href", "#")]);
        b.text(a, "b");
        b.el(Some(btn), "input", &[]);
    });
    assert_eq!(r.result, "failed");
    assert_eq!(
        (r.first()[0].data.clone(), r.first()[0].related),
        (Value::Null, 2)
    );
    let r = run("nested-interactive", |b, body, _| {
        let btn = b.el(Some(body), "button", &[]);
        b.el(Some(btn), "a", &[("href", "#")]);
        b.el(Some(btn), "a", &[("href", "#"), ("tabindex", "-1")]);
    });
    assert_eq!(r.first()[0].data, json!({"messageKey": "notHidden"}));
    assert_eq!(r.first()[0].related, 1);
    let r = run("nested-interactive", |b, body, _| {
        let btn = b.el(Some(body), "button", &[]);
        b.el(Some(btn), "span", &[("tabindex", "0")]);
        b.el(Some(btn), "button", &[("disabled", "")]);
    });
    assert_eq!(r.groups(), ["passes", "passes"]);
    let r = run("nested-interactive", |b, body, _| {
        let btn = b.el(Some(body), "button", &[]);
        let inner = b.el(Some(btn), "span", &[("role", "link"), ("tabindex", "0")]);
        b.el(Some(inner), "a", &[("href", "#")]);
    });
    assert_eq!(r.first()[0].related, 1);
    for role in ["foo button", "link", "treeitem"] {
        assert_eq!(
            one_el("nested-interactive", "div", &[("role", role)], None).result,
            "inapplicable",
            "{role}"
        );
    }
    assert_eq!(
        one_el("nested-interactive", "summary", &[], None).result,
        "passed"
    );
}
