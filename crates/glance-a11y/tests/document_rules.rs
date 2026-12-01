//! document-title and html-has-lang over hand-built snapshots
//! (docs/spec/rules-structure-media-document.md case tables).

mod support;

use glance_a11y::RunOptions;
use glance_a11y::snapshot::NodeId;
use serde_json::{Value, json};
use support::{Builder, ReplayHost, page};

fn run(snap: &glance_a11y::snapshot::Snapshot, rule: &str) -> Value {
    // Applicability reads the root's visibility to assistive technology, so styles answer.
    let mut host = ReplayHost::new().with_default_style();
    let opts = RunOptions::for_rules(&[rule]).unwrap();
    let out = glance_a11y::run(snap, &mut host, &opts).unwrap();
    serde_json::from_str::<Value>(&out.to_json().unwrap()).unwrap()["rules"][0].clone()
}

#[test]
fn document_title_passes_with_a_title() {
    let (mut b, _) = page(Some("en"));
    b.title("t");
    let r = run(&b.build(), "document-title");
    assert_eq!(r["result"], "passed");
    assert_eq!(r["impact"], Value::Null);
    let node = &r["passes"][0];
    assert_eq!(node["target"], json!(["html"]));
    assert_eq!(
        node["any"],
        json!([{"id": "doc-has-title", "impact": "serious", "data": null, "related": []}])
    );
    assert_eq!(node["impact"], Value::Null);
}

#[test]
fn document_title_fails_without_one() {
    let (b, _) = page(Some("en"));
    let r = run(&b.build(), "document-title");
    assert_eq!(r["result"], "failed");
    assert_eq!(r["impact"], "serious");
    assert_eq!(r["violations"][0]["impact"], "serious");
    assert_eq!(r["violations"][0]["any"][0]["id"], "doc-has-title");
}

#[test]
fn document_title_is_inapplicable_when_html_is_out_of_context() {
    let (mut b, _) = page(Some("en"));
    b.exclude(glance_a11y::snapshot::NodeId(0));
    b.title("t");
    let r = run(&b.build(), "document-title");
    assert_eq!(r["result"], "inapplicable");
}

fn lang_case(attrs: &[(&str, &str)]) -> Value {
    let mut b = Builder::new();
    let html = b.el(None, "html", attrs);
    b.el(Some(html), "body", &[("lang", "en")]);
    run(&b.build(), "html-has-lang")
}

#[test]
fn html_has_lang_cases() {
    assert_eq!(lang_case(&[("lang", "en")])["result"], "passed");
    assert_eq!(lang_case(&[("lang", "zz-invalid")])["result"], "passed");
    for attrs in [vec![], vec![("lang", "")], vec![("lang", " ")]] {
        let r = lang_case(&attrs);
        assert_eq!(r["result"], "failed");
        assert_eq!(
            r["violations"][0]["any"][0]["data"],
            json!({"messageKey": "noLang"})
        );
    }
    let r = lang_case(&[("xml:lang", "en")]);
    assert_eq!(
        r["violations"][0]["any"][0]["data"],
        json!({"messageKey": "noXHTML"})
    );
}

#[test]
fn html_has_lang_counts_xml_lang_only_when_lang_is_not_listed() {
    let (b, _) = {
        let mut b = Builder::new();
        let html = b.el(None, "html", &[("xml:lang", "en")]);
        b.el(Some(html), "body", &[]);
        (b, html)
    };
    let mut opts = RunOptions::for_rules(&["html-has-lang"]).unwrap();
    opts.checks.get_mut("has-lang").unwrap().options = json!({"attributes": ["xml:lang"]});
    let out = glance_a11y::run(
        &b.build(),
        &mut ReplayHost::new().with_default_style(),
        &opts,
    )
    .unwrap();
    assert_eq!(
        out.rules[0].result,
        glance_a11y::results::RuleResult::Passed
    );
}

#[test]
fn html_has_lang_rejects_malformed_options_as_a_rule_error() {
    let (b, _) = page(Some("en"));
    let mut opts = RunOptions::for_rules(&["html-has-lang"]).unwrap();
    opts.checks.get_mut("has-lang").unwrap().options = json!({"attributes": 5});
    let out = glance_a11y::run(
        &b.build(),
        &mut ReplayHost::new().with_default_style(),
        &opts,
    )
    .unwrap();
    let r: Value = serde_json::from_str(&out.to_json().unwrap()).unwrap();
    let r = &r["rules"][0];
    assert_eq!(r["result"], "cantTell");
    assert_eq!(r["error"]["method"], "has-lang#evaluate");
    assert_eq!(r["error"]["name"], "TypeError");
    assert_eq!(r["incomplete"][0]["any"], json!([]));
    assert_eq!(r["incomplete"][0]["none"][0]["id"], "error-occurred");
    assert_eq!(r["incomplete"][0]["impact"], "serious");
    assert_eq!(r["impact"], "serious");
}

#[test]
fn a_root_hidden_from_assistive_technology_is_inapplicable() {
    for rule in ["document-title", "html-has-lang"] {
        let (mut b, _) = page(Some("en"));
        b.title("t");
        b.set_attr(NodeId(0), "aria-hidden", "true");
        assert_eq!(run(&b.build(), rule)["result"], "inapplicable", "{rule}");
        let (mut b, body) = page(Some("en"));
        let d = b.el(Some(body), "dialog", &[("open", "")]);
        b.modal(d);
        assert_eq!(
            run(&b.build(), rule)["result"],
            "inapplicable",
            "{rule} behind a modal"
        );
        let (mut b, body) = page(Some("en"));
        b.title("t");
        b.el(Some(body), "iframe", &[]);
        let d = b.el(Some(body), "dialog", &[("open", "")]);
        b.modal(d);
        assert_ne!(
            run(&b.build(), rule)["result"],
            "inapplicable",
            "{rule} behind a modal, beside a frame"
        );
    }
}
