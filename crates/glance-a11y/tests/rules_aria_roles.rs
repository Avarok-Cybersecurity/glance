//! aria-roles, aria-deprecated-role, aria-roledescription and aria-braille-equivalent over
//! hand-built snapshots (docs/spec/rules-aria-roles.md).

mod support;

use serde_json::{Value, json};
use support::rules::{data, result, run_rule};

type Attrs = &'static [(&'static str, &'static str)];

fn el(
    rule: &str,
    opts: &[(&str, Value)],
    tag: &'static str,
    attrs: Attrs,
    text: &'static str,
) -> Value {
    run_rule(rule, opts, |b, body, _| {
        let n = b.el(Some(body), tag, attrs);
        if !text.is_empty() {
            b.text(n, text);
        }
    })
}

fn div(rule: &str, attrs: Attrs) -> Value {
    el(rule, &[], "div", attrs, "a")
}

#[test]
fn roles() {
    let r = "aria-roles";
    assert_eq!(result(&div(r, &[("role", "button")])), "passed");
    let bad = div(r, &[("role", "Foo BAR")]);
    assert_eq!(
        (result(&bad), data(&bad, "invalidrole")),
        ("failed", Some(json!(["Foo", "BAR"])))
    );
    assert_eq!(result(&div(r, &[("role", "foo button")])), "passed");
    let abs = div(r, &[("role", "button widget")]);
    assert_eq!(data(&abs, "abstractrole"), Some(json!(["widget"])));
    assert_eq!(result(&div(r, &[("role", "WIDGET")])), "passed");
    assert_eq!(result(&div(r, &[("role", "  ")])), "inapplicable");
}

#[test]
fn deprecated_role() {
    let r = "aria-deprecated-role";
    let d = div(r, &[("role", "DIRECTORY")]);
    assert_eq!(
        (result(&d), data(&d, "deprecatedrole")),
        ("failed", Some(json!("directory")))
    );
    assert_eq!(result(&div(r, &[("role", "list directory")])), "passed");
    assert_eq!(result(&div(r, &[("role", "foo directory")])), "failed");
    assert_eq!(result(&div(r, &[("role", "")])), "inapplicable");
}

#[test]
fn roledescription() {
    let r = "aria-roledescription";
    let o = [(r, json!({"supportedRoles": ["button", "img"]}))];
    let rd = &[("aria-roledescription", "x")];
    assert_eq!(result(&el(r, &o, "button", rd, "a")), "passed");
    assert_eq!(result(&el(r, &o, "div", rd, "a")), "failed");
    assert_eq!(
        result(&el(
            r,
            &o,
            "div",
            &[("role", "doc-chapter"), ("aria-roledescription", "x")],
            "a"
        )),
        "failed"
    );
    let region = &[
        ("role", "region"),
        ("aria-label", "r"),
        ("aria-roledescription", "x"),
    ];
    assert_eq!(result(&el(r, &o, "div", region, "a")), "cantTell");
    let only_region = [(r, json!({"supportedRoles": ["region"]}))];
    assert_eq!(result(&el(r, &only_region, "div", region, "a")), "passed");
}

#[test]
fn braille_equivalent() {
    let r = "aria-braille-equivalent";
    assert_eq!(
        result(&el(
            r,
            &[],
            "button",
            &[("aria-braillelabel", "bt")],
            "Save"
        )),
        "passed"
    );
    assert_eq!(
        result(&el(r, &[], "button", &[("aria-braillelabel", "bt")], "")),
        "cantTell"
    );
    assert_eq!(
        result(&el(r, &[], "button", &[("aria-braillelabel", "")], "")),
        "passed"
    );
    let none = el(r, &[], "div", &[("aria-brailleroledescription", "s")], "a");
    let key =
        |v: &Value| data(v, "braille-roledescription-equivalent").map(|d| d["messageKey"].clone());
    assert_eq!(key(&none), Some(json!("noRoleDescription")));
    let empty = el(
        r,
        &[],
        "div",
        &[
            ("aria-roledescription", " "),
            ("aria-brailleroledescription", "s"),
        ],
        "a",
    );
    assert_eq!(key(&empty), Some(json!("emptyRoleDescription")));
}
