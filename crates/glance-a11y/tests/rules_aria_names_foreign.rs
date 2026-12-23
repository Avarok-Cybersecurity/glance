//! The ARIA widget name rules on SVG and MathML elements (docs/spec/rules-aria-names.md;
//! observed, black-box: conformance/cases/aria-command-name/22-math-svg-button.html,
//! 23-svg-button.html, 24-math-button.html, 25-svg-math-other-roles.html).

mod rule_support;
mod support;

use glance_a11y::generated::snapshot_columns::{NS_MATHML, NS_SVG};
use rule_support::run;

const NAME_RULES: [(&str, &str); 7] = [
    ("aria-command-name", "button"),
    ("aria-input-field-name", "textbox"),
    ("aria-meter-name", "meter"),
    ("aria-progressbar-name", "progressbar"),
    ("aria-tab-name", "tab"),
    ("aria-toggle-field-name", "checkbox"),
    ("aria-tooltip-name", "tooltip"),
];

#[test]
fn an_svg_element_is_never_selected_but_its_descendants_are() {
    for (rule, role) in NAME_RULES {
        let r = run(rule, |b, body, _| {
            let s = b.el(Some(body), "svg", &[("role", role), ("aria-label", "s")]);
            b.ns(s, NS_SVG);
        });
        assert_eq!(r.result, "inapplicable", "{rule}");
    }
    let nested = run("aria-command-name", |b, body, _| {
        let outer = b.el(Some(body), "svg", &[]);
        b.ns(outer, NS_SVG);
        let inner = b.el(Some(outer), "svg", &[("role", "button")]);
        b.ns(inner, NS_SVG);
    });
    assert_eq!(nested.result, "inapplicable");
    let rect = run("aria-command-name", |b, body, _| {
        let s = b.el(Some(body), "svg", &[]);
        b.ns(s, NS_SVG);
        let r = b.el(Some(s), "rect", &[("role", "button"), ("aria-label", "r")]);
        b.ns(r, NS_SVG);
    });
    assert_eq!(
        (rect.result.as_str(), rect.ids()),
        ("passed", vec!["aria-label"])
    );
}

fn math_root(rule: &str, attrs: &[(&str, &str)]) -> rule_support::Outcome {
    run(rule, |b, body, _| {
        let m = b.el(Some(body), "math", attrs);
        b.ns(m, NS_MATHML);
        let mi = b.el(Some(m), "mi", &[]);
        b.ns(mi, NS_MATHML);
        b.text(mi, "x");
    })
}

#[test]
fn a_math_root_has_no_visible_text_but_its_descendants_do() {
    let bare = math_root("aria-command-name", &[("role", "button")]);
    assert_eq!(bare.result, "failed");
    assert_eq!(bare.check("has-visible-text").group, "any");
    let labelled = math_root(
        "aria-command-name",
        &[("role", "button"), ("aria-label", "m")],
    );
    assert_eq!(
        (labelled.result.as_str(), labelled.ids()),
        ("passed", vec!["aria-label"])
    );
    for (rule, role) in [("aria-tab-name", "tab"), ("aria-tooltip-name", "tooltip")] {
        assert_eq!(
            math_root(rule, &[("role", role)]).result,
            "failed",
            "{rule}"
        );
    }
    let mrow = run("aria-command-name", |b, body, _| {
        let m = b.el(Some(body), "math", &[]);
        b.ns(m, NS_MATHML);
        let row = b.el(Some(m), "mrow", &[("role", "button")]);
        b.ns(row, NS_MATHML);
        b.text(row, "z");
    });
    assert_eq!(
        (mrow.result.as_str(), mrow.ids()),
        ("passed", vec!["has-visible-text"])
    );
}
