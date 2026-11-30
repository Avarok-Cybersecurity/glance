//! form-field-multiple-labels over hand-built snapshots (docs/spec/rules-names-forms-fields.md).

mod rule_support;
mod support;

use rule_support::{one_el, run};
use support::replay::style;

#[test]
fn multiple_labels_are_reviewed_unless_hidden() {
    let two = |second_hidden: bool| {
        run("form-field-multiple-labels", move |b, body, h| {
            let a = b.el(Some(body), "label", &[("for", "i")]);
            b.text(a, "A");
            let second = b.el(Some(body), "label", &[("for", "i")]);
            b.text(second, "B");
            b.el(Some(body), "input", &[("id", "i")]);
            if second_hidden {
                h.styles.insert(second.0, style(&[("display", "none")]));
            }
        })
    };
    let r = two(false);
    assert_eq!(r.result, "cantTell");
    assert_eq!(r.check("multiple-label").related, 2);
    let r = two(true);
    assert_eq!(
        (r.result.as_str(), r.check("multiple-label").related),
        ("passed", 1)
    );
    let r = run("form-field-multiple-labels", |b, body, _| {
        let a = b.el(Some(body), "label", &[("for", "i")]);
        b.el(
            Some(body),
            "label",
            &[("for", "i"), ("aria-hidden", "true")],
        );
        b.text(a, "A");
        b.el(Some(body), "input", &[("id", "i")]);
    });
    assert_eq!(r.result, "cantTell");
    let r = run("form-field-multiple-labels", |b, body, _| {
        let a = b.el(Some(body), "label", &[("for", "i")]);
        b.text(a, "A");
        b.el(Some(body), "input", &[("id", "i")]);
    });
    assert_eq!(
        (r.result.as_str(), r.check("multiple-label").related),
        ("passed", 1)
    );
    assert_eq!(
        one_el(
            "form-field-multiple-labels",
            "input",
            &[("type", "button")],
            None
        )
        .result,
        "inapplicable"
    );
}
