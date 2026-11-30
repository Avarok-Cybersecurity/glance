//! aria-allowed-attr and aria-conditional-attr over hand-built snapshots
//! (docs/spec/rules-aria-attrs-allowed.md).

mod support;

use glance_a11y::aria::{CaseVerdict, case_verdict};
use serde_json::{Value, json};
use support::rules::{data, result, run_rule};

type Attrs = &'static [(&'static str, &'static str)];

fn el(rule: &str, tag: &'static str, attrs: Attrs) -> Value {
    run_rule(rule, &[], |b, body, _| {
        let n = b.el(Some(body), tag, attrs);
        b.text(n, "a");
    })
}

const A: &str = "aria-allowed-attr";

#[test]
fn supported_attributes() {
    let r = el(A, "button", &[("aria-pressed", "true")]);
    assert_eq!(result(&r), "passed");
    let r = el(
        A,
        "div",
        &[
            ("role", "link"),
            ("aria-checked", "true"),
            ("aria-selected", "true"),
        ],
    );
    let want = json!({"messageKey": "plural", "values": ["aria-checked=\"true\"", "aria-selected=\"true\""]});
    assert_eq!(data(&r, A), Some(want));
    let r = el(A, "span", &[("role", "presentation"), ("aria-checked", "")]);
    let want = json!({"messageKey": "singular", "values": ["aria-checked=\"\""]});
    assert_eq!(data(&r, A), Some(want));
    assert_eq!(
        result(&el(
            A,
            "input",
            &[("type", "email"), ("aria-expanded", "true")]
        )),
        "failed"
    );
    assert_eq!(result(&el(A, "h1", &[("aria-expanded", "true")])), "passed");
    assert_eq!(result(&el(A, "div", &[("aria-foo", "x")])), "passed");
    let opts = [(A, json!({"link": ["aria-checked"]}))];
    let r = run_rule(A, &opts, |b, body, _| {
        b.el(
            Some(body),
            "div",
            &[("role", "link"), ("aria-checked", "true")],
        );
    });
    assert_eq!(result(&r), "passed");
}

#[test]
fn dpub_roles_keep_the_native_role_attributes() {
    let link = &[
        ("href", "#"),
        ("role", "doc-backlink"),
        ("aria-expanded", "true"),
    ];
    assert_eq!(result(&el(A, "a", link)), "passed");
    let div = &[("role", "doc-backlink"), ("aria-expanded", "true")];
    assert_eq!(result(&el(A, "div", div)), "failed");
    let pressed = &[
        ("href", "#"),
        ("role", "doc-backlink"),
        ("aria-pressed", "true"),
    ];
    assert_eq!(result(&el(A, "a", pressed)), "failed");
}

#[test]
fn element_and_deprecated_checks() {
    let r = el(A, "br", &[("aria-label", "x")]);
    let want = json!({"messageKey": "singular", "nodeName": "br", "values": "aria-label=\"x\""});
    assert_eq!(data(&r, "aria-allowed-attr-elm"), Some(want));
    assert_eq!(result(&el(A, "br", &[("aria-foo", "x")])), "passed");
    let r = el(A, "div", &[("aria-grabbed", "true")]);
    assert_eq!(
        (result(&r), data(&r, "aria-no-deprecated-attr")),
        ("cantTell", Some(json!(["aria-grabbed"])))
    );
}

#[test]
fn case_sensitive_values() {
    assert_eq!(case_verdict("aria-busy", "TRUE"), CaseVerdict::Misread);
    assert_eq!(
        case_verdict("aria-busy", "FALSE"),
        CaseVerdict::SameByFallback
    );
    assert_eq!(
        case_verdict("aria-required", "True"),
        CaseVerdict::SameByFallback
    );
    assert_eq!(
        case_verdict("aria-relevant", "ADDITIONS TEXT"),
        CaseVerdict::SameByFallback
    );
    assert_eq!(case_verdict("aria-busy", "true"), CaseVerdict::Fine);
    assert_eq!(case_verdict("aria-expanded", "TRUE"), CaseVerdict::Fine);
    let r = el(
        A,
        "div",
        &[
            ("role", "checkbox"),
            ("aria-checked", "TRUE"),
            ("aria-busy", "FALSE"),
        ],
    );
    let want = json!({"messageKey": "caseSensitive", "values": ["aria-checked=\"TRUE\""]});
    assert_eq!((result(&r), data(&r, A)), ("failed", Some(want)));
    let r = el(
        A,
        "div",
        &[
            ("role", "checkbox"),
            ("aria-checked", "true"),
            ("aria-required", "TRUE"),
        ],
    );
    assert_eq!(result(&r), "cantTell");
    // An unsupported attribute is reported instead.
    let r = el(A, "div", &[("role", "link"), ("aria-checked", "TRUE")]);
    assert_eq!(data(&r, A).unwrap()["messageKey"], "singular");
}

const C: &str = "aria-conditional-attr";

fn checkbox(
    ty: &'static str,
    aria_checked: &'static str,
    state: u8,
    role: Option<&'static str>,
) -> Value {
    run_rule(C, &[], |b, body, _| {
        let mut attrs = vec![("type", ty), ("aria-checked", aria_checked)];
        attrs.extend(role.map(|r| ("role", r)));
        let n = b.el(Some(body), "input", &attrs);
        b.check(n, state);
    })
}

#[test]
fn native_check_state() {
    assert_eq!(result(&checkbox("checkbox", "true", 1, None)), "passed");
    let r = checkbox("checkbox", "true", 0, None);
    assert_eq!(
        data(&r, C),
        Some(json!({"messageKey": "checkbox", "checkState": "false"}))
    );
    assert_eq!(result(&checkbox("checkbox", "mixed", 2, None)), "passed");
    let r = checkbox("checkbox", "true", 2, None);
    assert_eq!(data(&r, C).unwrap()["checkState"], "mixed");
    assert_eq!(result(&checkbox("checkbox", "TRUE", 1, None)), "passed");
    assert_eq!(result(&checkbox("checkbox", "foo", 0, None)), "passed");
    assert_eq!(
        data(&checkbox("radio", "true", 0, None), C).unwrap()["messageKey"],
        "radio"
    );
    assert_eq!(
        result(&checkbox("checkbox", "true", 0, Some("switch"))),
        "passed"
    );
}

fn row(container: &'static str, attrs: Attrs) -> Value {
    run_rule(C, &[], |b, body, _| {
        let t = b.el(Some(body), "div", &[("role", container)]);
        let g = b.el(Some(t), "div", &[("role", "rowgroup")]);
        b.el(Some(g), "div", attrs);
    })
}

#[test]
fn rows_in_tables() {
    let attrs = &[("role", "row"), ("aria-level", "1"), ("aria-posinset", "1")];
    let want = json!({"messageKey": "rowPlural", "invalidAttrs": ["aria-posinset", "aria-level"], "ownerRole": "table"});
    assert_eq!(data(&row("table", attrs), C), Some(want));
    assert_eq!(data(&row("grid", attrs), C).unwrap()["ownerRole"], "grid");
    assert_eq!(result(&row("treegrid", attrs)), "passed");
    let fine = &[("role", "row"), ("aria-selected", "true")];
    assert_eq!(result(&row("table", fine)), "passed");
}
