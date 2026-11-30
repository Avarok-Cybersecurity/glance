//! aria-valid-attr and aria-valid-attr-value over hand-built snapshots
//! (docs/spec/rules-aria-attrs-valid.md).

mod support;

use serde_json::{Value, json};
use support::rules::{data, result, run_rule};

fn el(rule: &str, tag: &'static str, attrs: &'static [(&'static str, &'static str)]) -> Value {
    run_rule(rule, &[], |b, body, _| {
        let n = b.el(Some(body), tag, attrs);
        b.text(n, "a");
    })
}

fn div(rule: &str, attrs: &'static [(&'static str, &'static str)]) -> Value {
    el(rule, "div", attrs)
}

#[test]
fn valid_attr_names() {
    let r = div("aria-valid-attr", &[("aria-label", "x")]);
    assert_eq!(
        (result(&r), data(&r, "aria-valid-attr")),
        ("passed", Some(Value::Null))
    );
    let r = div("aria-valid-attr", &[("aria-lable", "x"), ("aria-foo", "1")]);
    assert_eq!(result(&r), "failed");
    assert_eq!(
        data(&r, "aria-valid-attr"),
        Some(json!(["aria-lable", "aria-foo"]))
    );
    assert_eq!(
        data(
            &div("aria-valid-attr", &[("aria-", "x")]),
            "aria-valid-attr"
        ),
        Some(json!(["aria-"]))
    );
    assert_eq!(
        result(&div("aria-valid-attr", &[("aria-Label", "x")])),
        "failed"
    );
    assert_eq!(
        result(&div("aria-valid-attr", &[("data-aria-x", "1")])),
        "inapplicable"
    );
    let draft = &[
        ("aria-grabbed", "true"),
        ("aria-braillelabel", "x"),
        ("aria-description", "y"),
    ];
    assert_eq!(result(&div("aria-valid-attr", draft)), "passed");
    let opts = [("aria-valid-attr", json!(["aria-foo"]))];
    let r = run_rule("aria-valid-attr", &opts, |b, body, _| {
        b.el(Some(body), "div", &[("aria-foo", "x")]);
    });
    assert_eq!(result(&r), "passed");
    let bad = [("aria-valid-attr", json!(5))];
    let r = run_rule("aria-valid-attr", &bad, |b, body, _| {
        b.el(Some(body), "div", &[("aria-foo", "x")]);
    });
    assert_eq!(result(&r), "cantTell");
}

#[test]
fn valid_attr_applicability() {
    let r = run_rule("aria-valid-attr", &[], |b, body, _| {
        let p = b.el(Some(body), "div", &[("aria-hidden", "true")]);
        b.el(Some(p), "span", &[("aria-lable", "x")]);
    });
    // The aria-hidden div itself is selected (it has an aria- attribute) only if it is
    // visible to assistive technology, which it is not.
    assert_eq!(result(&r), "inapplicable");
}

const V: &str = "aria-valid-attr-value";

#[test]
fn value_types() {
    let ok = div(V, &[("role", "checkbox"), ("aria-checked", "true")]);
    assert_eq!(result(&ok), "passed");
    let bad = div(V, &[("role", "checkbox"), ("aria-checked", "yes")]);
    assert_eq!(data(&bad, V), Some(json!(["aria-checked=\"yes\""])));
    let empty = div(V, &[("role", "checkbox"), ("aria-checked", "")]);
    assert_eq!(result(&empty), "cantTell");
    assert_eq!(
        data(&empty, V),
        Some(json!({"messageKey": "empty", "needsReview": "aria-checked"}))
    );
    let both = div(
        V,
        &[
            ("role", "checkbox"),
            ("aria-checked", ""),
            ("aria-current", "x"),
        ],
    );
    assert_eq!(
        data(&both, V),
        Some(json!({"messageKey": "ariaCurrent", "needsReview": "aria-current=\"x\""}))
    );
    let mixed = div(V, &[("aria-checked", "yes"), ("aria-busy", "")]);
    assert_eq!(
        (result(&mixed), data(&mixed, V)),
        ("failed", Some(json!(["aria-checked=\"yes\""])))
    );
    let skipped = run_rule(V, &[(V, json!(["aria-checked"]))], |b, body, _| {
        b.el(
            Some(body),
            "div",
            &[("role", "checkbox"), ("aria-checked", "yes")],
        );
    });
    assert_eq!(result(&skipped), "passed");
}

#[test]
fn id_references() {
    let r = div(V, &[("role", "region"), ("aria-labelledby", "nope")]);
    assert_eq!(
        data(&r, V),
        Some(json!({"messageKey": "noId", "needsReview": "aria-labelledby=\"nope\""}))
    );
    let shadowed = run_rule(V, &[], |b, body, _| {
        b.el(
            Some(body),
            "div",
            &[("role", "region"), ("aria-labelledby", "nope")],
        );
        let host = b.el(Some(body), "div", &[]);
        b.shadow(host);
    });
    assert_eq!(data(&shadowed, V).unwrap()["messageKey"], "noIdShadow");
    assert_eq!(
        data(&div(V, &[("aria-owns", "nope")]), V),
        Some(json!(["aria-owns=\"nope\""]))
    );
    assert_eq!(result(&div(V, &[("aria-actions", "nope")])), "failed");
    let collapsed = &[
        ("role", "combobox"),
        ("aria-expanded", "false"),
        ("aria-controls", "nope"),
    ];
    assert_eq!(result(&el(V, "input", collapsed)), "passed");
    let open = &[
        ("role", "combobox"),
        ("aria-expanded", "true"),
        ("aria-controls", "nope"),
    ];
    assert_eq!(result(&el(V, "input", open)), "failed");
    let r = run_rule(V, &[], |b, body, _| {
        b.el(Some(body), "div", &[("aria-labelledby", "zz nope")]);
        b.el(Some(body), "p", &[("id", "zz")]);
    });
    assert_eq!(result(&r), "passed");
}

fn errormessage(
    target: &'static [(&'static str, &'static str)],
    extra: &'static [(&'static str, &'static str)],
) -> Value {
    run_rule(V, &[], |b, body, h| {
        let mut attrs = vec![("aria-invalid", "true"), ("aria-errormessage", "e")];
        attrs.extend_from_slice(extra);
        b.el(Some(body), "input", &attrs);
        let p = b.el(Some(body), "p", target);
        b.text(p, "bad");
        if target.contains(&("style", "display:none")) {
            h.styles
                .insert(p.0, support::replay::style(&[("display", "none")]));
        }
    })
}

#[test]
fn errormessage_targets() {
    assert_eq!(result(&errormessage(&[("id", "e")], &[])), "failed");
    assert_eq!(
        result(&errormessage(&[("id", "e"), ("role", "alert")], &[])),
        "passed"
    );
    assert_eq!(
        result(&errormessage(&[("id", "e"), ("aria-live", "polite")], &[])),
        "passed"
    );
    assert_eq!(
        result(&errormessage(&[("id", "e")], &[("aria-describedby", "e")])),
        "passed"
    );
    let hidden = errormessage(&[("id", "e"), ("style", "display:none")], &[]);
    assert_eq!(
        data(&hidden, "aria-errormessage"),
        Some(json!({"messageKey": "hidden", "values": ["e"]}))
    );
    let missing = errormessage(&[("id", "f")], &[]);
    assert_eq!(
        (result(&missing), data(&missing, "aria-errormessage")),
        ("cantTell", Some(json!(["e"])))
    );
    let two = el(
        V,
        "input",
        &[("aria-invalid", "true"), ("aria-errormessage", "e f")],
    );
    assert_eq!(
        data(&two, "aria-errormessage"),
        Some(json!({"messageKey": "unsupported", "values": ["e", "f"]}))
    );
    let empty = el(
        V,
        "input",
        &[("aria-invalid", "true"), ("aria-errormessage", "")],
    );
    assert_eq!(
        (result(&empty), data(&empty, "aria-errormessage")),
        ("passed", Some(json!([""])))
    );
    let valid = el(
        V,
        "input",
        &[("aria-invalid", "false"), ("aria-errormessage", "nope")],
    );
    assert_eq!(result(&valid), "passed");
}

#[test]
fn level_review() {
    assert_eq!(
        result(&div(V, &[("role", "heading"), ("aria-level", "7")])),
        "cantTell"
    );
    assert_eq!(
        result(&div(V, &[("role", "heading"), ("aria-level", "6")])),
        "passed"
    );
    assert_eq!(result(&el(V, "h2", &[("aria-level", "8")])), "cantTell");
}
