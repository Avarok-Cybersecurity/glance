//! aria-prohibited-attr and aria-required-attr over hand-built snapshots
//! (docs/spec/rules-aria-attrs-prohibited-required.md).

mod support;

use serde_json::{Value, json};
use support::rules::{data, result, run_rule};

type Attrs = &'static [(&'static str, &'static str)];

fn el(rule: &str, tag: &'static str, attrs: Attrs, text: &'static str) -> Value {
    run_rule(rule, &[], |b, body, _| {
        let n = b.el(Some(body), tag, attrs);
        if !text.is_empty() {
            b.text(n, text);
        }
    })
}

const P: &str = "aria-prohibited-attr";

#[test]
fn prohibited_outcomes() {
    let r = el(P, "div", &[("aria-label", "x")], "a");
    let want = json!({"role": null, "nodeName": "div", "messageKey": "noRoleSingular", "prohibited": ["aria-label"]});
    assert_eq!((result(&r), data(&r, P)), ("cantTell", Some(want)));
    assert_eq!(result(&el(P, "div", &[("aria-label", "x")], "")), "failed");
    assert_eq!(result(&el(P, "div", &[("aria-label", "  ")], "")), "passed");
    let r = el(P, "div", &[("aria-labelledby", "nope")], "");
    assert_eq!(
        (result(&r), data(&r, P).unwrap()["messageKey"].clone()),
        ("cantTell", json!("unresolvedLabel"))
    );
    let r = el(
        P,
        "span",
        &[("aria-label", "x"), ("aria-labelledby", "nope")],
        "",
    );
    assert_eq!(
        (result(&r), data(&r, P).unwrap()["messageKey"].clone()),
        ("failed", json!("noRolePlural"))
    );
    let r = run_rule(P, &[], |b, body, _| {
        b.el(
            Some(body),
            "span",
            &[("aria-label", "x"), ("aria-labelledby", "zz")],
        );
        b.el(Some(body), "p", &[("id", "zz")]);
    });
    assert_eq!(data(&r, P).unwrap()["messageKey"], "visibleLabelPlural");
}

#[test]
fn prohibited_roles() {
    let r = el(P, "div", &[("role", "paragraph"), ("aria-label", "x")], "");
    assert_eq!(data(&r, P).unwrap()["messageKey"], "hasRoleSingular");
    let r = el(P, "button", &[("role", "none"), ("aria-label", "x")], "a");
    assert_eq!(data(&r, P).unwrap()["role"], "button");
    assert_eq!(
        data(
            &el(
                P,
                "div",
                &[("role", "none button"), ("aria-label", "x")],
                ""
            ),
            P
        )
        .unwrap()["role"],
        Value::Null
    );
    let r = el(
        P,
        "span",
        &[("role", "doc-pagebreak"), ("aria-label", "x")],
        "",
    );
    assert_eq!(data(&r, P).unwrap()["messageKey"], "noRoleSingular");
    let section = &[("role", "doc-abstract"), ("aria-label", "x")];
    assert_eq!(result(&el(P, "section", section, "")), "passed");
    assert_eq!(
        result(&el(P, "a", &[("href", "#"), ("aria-label", "x")], "")),
        "passed"
    );
    assert_eq!(
        result(&el(
            P,
            "div",
            &[("role", "button"), ("aria-label", "x")],
            ""
        )),
        "passed"
    );
    let opts = [(P, json!({"elementsAllowedAriaLabel": ["div"]}))];
    let r = run_rule(P, &opts, |b, body, _| {
        b.el(Some(body), "div", &[("aria-label", "x")]);
    });
    assert_eq!(result(&r), "passed");
}

const R: &str = "aria-required-attr";

#[test]
fn required_attributes() {
    let r = el(R, "div", &[("role", "checkbox")], "x");
    assert_eq!(
        (result(&r), data(&r, R)),
        ("failed", Some(json!(["aria-checked"])))
    );
    assert_eq!(
        data(
            &el(
                R,
                "div",
                &[("role", "checkbox"), ("aria-checked", " ")],
                "x"
            ),
            R
        ),
        Some(json!(["aria-checked"]))
    );
    assert_eq!(
        data(&el(R, "div", &[("role", "combobox")], "x"), R),
        Some(json!(["aria-expanded", "aria-controls"]))
    );
    assert_eq!(
        result(&el(
            R,
            "div",
            &[("role", "combobox"), ("aria-expanded", "FALSE")],
            "x"
        )),
        "passed"
    );
    assert_eq!(
        data(
            &el(
                R,
                "div",
                &[("role", "combobox"), ("aria-expanded", "true")],
                "x"
            ),
            R
        ),
        Some(json!(["aria-controls"]))
    );
    assert_eq!(
        result(&el(R, "div", &[("role", "separator")], "x")),
        "passed"
    );
    assert_eq!(
        result(&el(
            R,
            "div",
            &[("role", "separator"), ("tabindex", "0")],
            "x"
        )),
        "failed"
    );
    assert_eq!(
        result(&el(R, "input", &[("type", "checkbox")], "")),
        "inapplicable"
    );
}

#[test]
fn native_elements_supply_values() {
    assert_eq!(
        result(&el(
            R,
            "input",
            &[("type", "checkbox"), ("role", "switch")],
            ""
        )),
        "passed"
    );
    assert_eq!(result(&el(R, "h2", &[("role", "heading")], "x")), "passed");
    assert_eq!(result(&el(R, "p", &[("role", "heading")], "x")), "failed");
    assert_eq!(result(&el(R, "input", &[("role", "slider")], "")), "passed");
    assert_eq!(
        result(&el(R, "progress", &[("role", "slider")], "")),
        "passed"
    );
    assert_eq!(result(&el(R, "meter", &[("role", "meter")], "")), "failed");
    assert_eq!(
        data(&el(R, "input", &[("role", "combobox")], ""), R),
        Some(json!(["aria-expanded", "aria-controls"]))
    );
}
