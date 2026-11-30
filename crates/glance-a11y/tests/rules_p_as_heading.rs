//! p-as-heading over hand-built snapshots (docs/spec/rules-structure-media-lists-text.md).

mod support;

use glance_a11y::snapshot::NodeId;
use support::replay::style;
use support::rule_pages::check_page;
use support::{Builder, ReplayHost};

const LONG: &str =
    "This paragraph is the body text that follows the candidate and runs to ninety chars.";

fn para(b: &mut Builder, parent: NodeId, text: &str) -> NodeId {
    let p = b.el(Some(parent), "p", &[]);
    b.text(p, text);
    p
}

/// A candidate `<p>` styled with `css` and `text`, then a plain `<p>` with `next`.
fn verdict(css: &'static [(&'static str, &'static str)], text: &str, next: &str) -> String {
    let (text, next) = (text.to_string(), next.to_string());
    check_page("p-as-heading", move |b, body, host: &mut ReplayHost| {
        let p = para(b, body, &text);
        host.styles.insert(p.0, style(css));
        para(b, body, &next);
    })
    .0
}

#[test]
fn margins() {
    assert_eq!(
        verdict(&[("font-weight", "700")], "Heading", LONG),
        "passed"
    );
    assert_eq!(
        verdict(&[("font-style", "italic")], "Heading", LONG),
        "passed"
    );
    assert_eq!(verdict(&[("font-size", "24px")], "Heading", LONG), "failed");
    assert_eq!(
        verdict(&[("font-size", "22.5px")], "Heading", LONG),
        "passed"
    );
    assert_eq!(verdict(&[("font-size", "23px")], "Heading", LONG), "failed");
    let bold_italic = &[("font-weight", "700"), ("font-style", "italic")];
    assert_eq!(verdict(bold_italic, "Heading", LONG), "failed");
    let light = &[("font-weight", "550"), ("font-style", "italic")];
    assert_eq!(verdict(light, "Heading", LONG), "passed");
    let oblique = &[("font-weight", "700"), ("font-style", "oblique")];
    assert_eq!(verdict(oblique, "Heading", LONG), "passed");
    let small_bold = &[("font-weight", "700"), ("font-size", "18.5px")];
    assert_eq!(verdict(small_bold, "Heading", LONG), "passed");
    let bold_19 = &[("font-weight", "700"), ("font-size", "19px")];
    assert_eq!(verdict(bold_19, "Heading", LONG), "failed");
}

#[test]
fn length_ratio() {
    let big = &[("font-size", "24px")];
    assert_eq!(
        verdict(big, "Heading text here", "Short para here.."),
        "cantTell"
    );
    assert_eq!(verdict(big, "Heading", "Short paragraph!"), "failed");
    assert_eq!(verdict(big, "Heading 12", "Short paragraph!"), "cantTell");
    assert_eq!(verdict(big, "Heading 11c", "Ten chars."), "passed");
}

#[test]
fn inner_style_and_applicability() {
    let (r, _) = check_page("p-as-heading", |b, body, host| {
        let p = b.el(Some(body), "p", &[]);
        let span = b.el(Some(p), "span", &[]);
        b.text(span, "Heading");
        host.styles.insert(span.0, style(&[("font-size", "30px")]));
        para(b, body, LONG);
    });
    assert_eq!(r, "failed");
    let (r, _) = check_page("p-as-heading", |b, body, host| {
        let q = b.el(Some(body), "blockquote", &[]);
        let p = para(b, q, "Heading");
        host.styles.insert(p.0, style(&[("font-size", "30px")]));
        para(b, q, LONG);
    });
    assert_eq!(r, "cantTell");
    let (r, _) = check_page("p-as-heading", |b, body, host| {
        let p = para(b, body, "Heading");
        host.styles.insert(p.0, style(&[("font-size", "30px")]));
        let d = b.el(Some(body), "div", &[]);
        b.text(d, LONG);
    });
    assert_eq!(r, "inapplicable");
    let (r, _) = check_page("p-as-heading", |b, body, host| {
        let p = para(b, body, "Heading");
        host.styles.insert(p.0, style(&[("font-size", "30px")]));
        let next = para(b, body, "Short paragraph!");
        host.styles.insert(next.0, style(&[("display", "none")]));
    });
    assert_eq!(r, "failed");
    let (r, _) = check_page("p-as-heading", |b, body, _| {
        let p = b.el(Some(body), "p", &[("role", "heading")]);
        b.text(p, "Heading");
        para(b, body, LONG);
    });
    assert_eq!(r, "inapplicable");
}

#[test]
fn prose_with_two_punctuation_runs_is_not_a_candidate() {
    assert_eq!(
        verdict(&[], "One sentence. Then another.", LONG),
        "inapplicable"
    );
    assert_eq!(verdict(&[], "a.b:c", LONG), "inapplicable");
    assert_eq!(verdict(&[], "Wait?! Really...", LONG), "inapplicable");
    assert_eq!(verdict(&[], "Wait?!", LONG), "passed");
    assert_eq!(verdict(&[], "One, two, three… four", LONG), "passed");
}

#[test]
fn the_next_paragraph_may_follow_other_elements() {
    let (r, _) = check_page("p-as-heading", |b, body, host| {
        let p = para(b, body, "Heading");
        host.styles.insert(p.0, style(&[("font-size", "30px")]));
        let d = b.el(Some(body), "div", &[]);
        b.text(d, "between");
        para(b, body, LONG);
    });
    assert_eq!(r, "failed");
    let (r, _) = check_page("p-as-heading", |b, body, host| {
        let p = para(b, body, "Heading");
        host.styles.insert(p.0, style(&[("font-size", "30px")]));
        para(b, body, " ");
        para(b, body, LONG);
    });
    assert_eq!(
        r, "passed",
        "an empty next paragraph is compared, ratio infinite"
    );
}

/// `Heading two` at 30px before LONG, after a paragraph styled with `prev`.
fn after(prev: &'static [(&'static str, &'static str)]) -> String {
    check_page("p-as-heading", move |b, body, host: &mut ReplayHost| {
        let first = para(b, body, "Lead");
        host.styles.insert(first.0, style(prev));
        let p = para(b, body, "Heading two");
        host.styles.insert(p.0, style(&[("font-size", "30px")]));
        para(b, body, LONG);
    })
    .0
}

#[test]
fn a_previous_paragraph_styled_alike_makes_a_failure_unclear() {
    assert_eq!(after(&[("font-size", "30px")]), "cantTell");
    assert_eq!(after(&[("font-size", "22px")]), "cantTell");
    assert_eq!(after(&[("font-size", "21px")]), "failed");
    assert_eq!(
        after(&[("font-size", "30px"), ("display", "none")]),
        "cantTell"
    );
}
