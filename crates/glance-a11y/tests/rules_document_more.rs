//! html-lang-valid, html-xml-lang-mismatch, valid-lang, meta-refresh and bypass over
//! hand-built snapshots (docs/spec/rules-structure-media-document.md).

mod support;

use glance_a11y::generated::snapshot_columns::NS_SVG;
use glance_a11y::rules::document::meta_refresh::redirect_delay;
use serde_json::json;
use support::replay::style;
use support::rule_pages::{Node, check_page, check_page_with, result, summary};
use support::{Builder, ReplayHost};

fn html_rule(rule: &str, attrs: &[(&str, &str)]) -> (String, Vec<Node>) {
    let mut b = Builder::new();
    let html = b.el(None, "html", attrs);
    b.el(Some(html), "head", &[]);
    let body = b.el(Some(html), "body", &[]);
    b.text(body, "Hello");
    let mut host = ReplayHost::new().with_default_style();
    summary(&result(rule, &b.build(), &mut host, |_| {}))
}

#[test]
fn html_lang_valid_cases() {
    for ok in ["en", "en-US", "EN", "en-zzzzzzzzz", "tlh", "und"] {
        assert_eq!(
            html_rule("html-lang-valid", &[("lang", ok)]).0,
            "passed",
            "{ok}"
        );
    }
    for bad in [
        "xyz",
        "english",
        "en_US",
        "zz-US",
        "i-klingon",
        "x-private",
        " ",
    ] {
        let (r, n) = html_rule("html-lang-valid", &[("lang", bad)]);
        assert_eq!(r, "failed", "{bad}");
        assert_eq!(n[0].data("valid-lang"), json!([format!("lang=\"{bad}\"")]));
    }
    assert_eq!(
        html_rule("html-lang-valid", &[("lang", "")]).0,
        "inapplicable"
    );
    let (_, n) = html_rule("html-lang-valid", &[("lang", "en"), ("xml:lang", "qqq")]);
    assert_eq!(n[0].data("valid-lang"), json!(["xml:lang=\"qqq\""]));
    assert_eq!(
        html_rule("html-lang-valid", &[("xml:lang", "qqq")]).0,
        "failed"
    );
}

#[test]
fn html_xml_lang_mismatch_cases() {
    let r = |a: &[(&str, &str)]| html_rule("html-xml-lang-mismatch", a).0;
    assert_eq!(r(&[("lang", "en-US"), ("xml:lang", "en-GB")]), "passed");
    assert_eq!(r(&[("lang", "EN"), ("xml:lang", "en")]), "passed");
    assert_eq!(r(&[("lang", "en"), ("xml:lang", "fr")]), "failed");
    assert_eq!(r(&[("lang", "en")]), "inapplicable");
    assert_eq!(r(&[("lang", "en"), ("xml:lang", "qqq")]), "inapplicable");
    assert_eq!(r(&[("lang", "en"), ("xml:lang", "")]), "inapplicable");
}

#[test]
fn valid_lang_cases() {
    let p = |attrs: &'static [(&'static str, &'static str)], text: &'static str| {
        check_page("valid-lang", move |b, body, _| {
            let el = b.el(Some(body), "p", attrs);
            b.text(el, text);
        })
    };
    assert_eq!(p(&[("lang", "fr")], "Bonjour").0, "passed");
    let (r, n) = p(&[("xml:lang", "xyz")], "Text");
    assert_eq!(
        (r.as_str(), n[0].data("valid-lang")),
        ("failed", json!(["xml:lang=\"xyz\""]))
    );
    assert_eq!(p(&[("lang", "")], "Text").0, "passed");
    assert_eq!(
        p(&[("lang", "xyz")], "  ").0,
        "passed",
        "no text, nothing judged"
    );
    assert_eq!(
        p(&[("lang", "xyz"), ("aria-hidden", "true")], "Text").0,
        "inapplicable"
    );
    let (r, _) = check_page("valid-lang", |b, body, _| {
        b.el(Some(body), "img", &[("alt", "Pic"), ("lang", "xyz")]);
    });
    assert_eq!(r, "failed", "an image's alt is text");
    let (r, _) = check_page("valid-lang", |b, body, h| {
        let el = b.el(Some(body), "p", &[("lang", "xyz")]);
        b.text(el, "Text");
        h.styles.insert(el.0, style(&[("display", "none")]));
    });
    assert_eq!(r, "inapplicable");
    let (r, n) = check_page_with(
        "valid-lang",
        |b, body, _| {
            let el = b.el(Some(body), "p", &[("lang", "xyz")]);
            b.text(el, "Text");
        },
        |o| {
            o.checks.get_mut("valid-lang").unwrap().options =
                json!({"attributes": ["lang"], "value": ["XYZ"]})
        },
    );
    assert_eq!(
        (r.as_str(), n.len()),
        ("passed", 1),
        "the value option replaces the registry"
    );
}

#[test]
fn redirect_delays() {
    assert_eq!(redirect_delay("5"), Some(5.0));
    assert_eq!(redirect_delay(" 3 ; url=/x"), Some(3.0));
    assert_eq!(redirect_delay("1.5"), Some(1.5));
    assert_eq!(redirect_delay("5."), Some(5.0));
    assert_eq!(redirect_delay("5 url=/x"), Some(5.0));
    assert_eq!(redirect_delay("5, url=/x"), Some(5.0));
    for bad in ["abc", "", "-1", "5abc", ".5"] {
        assert_eq!(redirect_delay(bad), None, "{bad}");
    }
}

fn meta(content: &'static str, options: Option<serde_json::Value>) -> (String, Vec<Node>) {
    check_page_with(
        "meta-refresh",
        move |b, body, _| {
            b.el(
                Some(body),
                "meta",
                &[("http-equiv", "refresh"), ("content", content)],
            );
        },
        move |o| {
            if let Some(v) = options {
                o.checks.get_mut("meta-refresh").unwrap().options = v;
            }
        },
    )
}

#[test]
fn meta_refresh_cases() {
    let (r, n) = meta("0; url=/x", None);
    assert_eq!(
        (r.as_str(), n[0].data("meta-refresh")),
        ("passed", json!({"redirectDelay": 0.0}))
    );
    let (r, n) = meta("72000; url=/x", None);
    assert_eq!(
        (r.as_str(), n[0].data("meta-refresh")),
        ("failed", json!({"redirectDelay": 72000.0}))
    );
    // The default upper bound is 72000 s, exclusive (ACT bc659a passed 3, bisz58 failed 2, 3).
    assert_eq!(meta("72000.5", None).0, "passed");
    assert_eq!(meta("72001; url=/x", None).0, "passed");
    let no_max = json!({"minDelay": 0, "maxDelay": false});
    assert_eq!(meta("72001", Some(no_max)).0, "failed");
    let (r, n) = meta("abc", None);
    assert_eq!(
        (r.as_str(), n[0].data("meta-refresh")),
        ("passed", json!(null))
    );
    let no_bounds = json!({"minDelay": false, "maxDelay": false});
    assert_eq!(meta("3", Some(no_bounds)).0, "failed");
    assert_eq!(
        meta("20", Some(json!({"minDelay": 0, "maxDelay": 10}))).0,
        "passed"
    );
    assert_eq!(
        meta("3", Some(json!({"minDelay": 5, "maxDelay": false}))).0,
        "passed"
    );
    assert_eq!(meta("20", Some(json!({"maxDelay": 10}))).0, "passed");
    let (r, _) = check_page("meta-refresh", |b, body, _| {
        b.el(
            Some(body),
            "meta",
            &[("http-equiv", "REFRESH"), ("content", "5")],
        );
    });
    assert_eq!(r, "inapplicable");
}

#[test]
fn bypass_cases() {
    let (r, _) = check_page("bypass", |b, body, _| {
        b.el(Some(body), "h1", &[]);
    });
    assert_eq!(r, "inapplicable", "no links");
    let (r, n) = check_page("bypass", |b, body, _| {
        b.el(Some(body), "a", &[("href", "#c")]);
    });
    assert_eq!(
        (r.as_str(), n[0].ids()),
        ("passed", vec!["internal-link-present"])
    );
    let (r, n) = check_page("bypass", |b, body, _| {
        b.el(Some(body), "a", &[("href", "#")]);
        b.el(Some(body), "nav", &[]);
    });
    assert_eq!((r.as_str(), n[0].ids().len()), ("cantTell", 3));
    let (r, n) = check_page("bypass", |b, body, _| {
        b.el(Some(body), "a", &[("href", "/a")]);
        let h = b.el(Some(body), "h2", &[]);
        b.text(h, "H");
        b.el(Some(body), "h1", &[("role", "none")]);
    });
    assert_eq!((r.as_str(), n[0].ids()), ("passed", vec!["header-present"]));
    assert_eq!(n[0].related("header-present"), 1);
    let (r, _) = check_page("bypass", |b, body, h| {
        b.el(Some(body), "a", &[("href", "/a")]);
        let m = b.el(Some(body), "main", &[]);
        h.styles.insert(m.0, style(&[("display", "none")]));
    });
    assert_eq!(r, "cantTell");
}

#[test]
fn bypass_counts_document_links_of_any_namespace() {
    let (r, _) = check_page("bypass", |b, body, _| {
        let svg = b.el(Some(body), "svg", &[]);
        let a = b.el(Some(svg), "a", &[("href", "#")]);
        b.ns(svg, NS_SVG);
        b.ns(a, NS_SVG);
    });
    assert_eq!(r, "cantTell", "an svg link counts");
    let (r, _) = check_page("bypass", |b, body, _| {
        let host = b.el(Some(body), "div", &[]);
        let root = b.shadow(host);
        let a = b.el(Some(host), "a", &[("href", "#")]);
        b.in_root(a, root);
    });
    assert_eq!(r, "inapplicable", "a shadow link does not");
}
