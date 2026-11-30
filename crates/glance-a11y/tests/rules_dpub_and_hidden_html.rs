//! Two observations the ARIA rules' cases exposed in the structure and document rules: a list
//! child whose role attribute starts with a DPUB role keeps its native role, and the `<html>`
//! lang rules leave a page whose `<html>` is hidden from assistive technology alone.

mod support;

use support::rule_pages::{check_page, result, summary};
use support::{Builder, ReplayHost};

#[test]
fn a_dpub_role_on_a_list_child_keeps_the_native_listitem() {
    for role in ["doc-biblioentry", "DOC-PAGEBREAK", "doc-noteref button"] {
        let (r, _) = check_page("list", |b, body, _| {
            let ul = b.el(Some(body), "ul", &[]);
            let li = b.el(Some(ul), "li", &[("role", role)]);
            b.text(li, "a");
        });
        assert_eq!(r, "passed", "{role}");
    }
    let (r, _) = check_page("list", |b, body, _| {
        let ul = b.el(Some(body), "ul", &[]);
        let li = b.el(Some(ul), "li", &[("role", "button")]);
        b.text(li, "a");
    });
    assert_eq!(r, "failed", "another role still offends");
}

#[test]
fn the_html_lang_rules_skip_an_html_hidden_from_at() {
    for (rule, lang) in [("html-lang-valid", "xyz"), ("html-xml-lang-mismatch", "en")] {
        let mut b = Builder::new();
        let attrs = [("lang", lang), ("xml:lang", "en"), ("aria-hidden", "true")];
        let html = b.el(None, "html", &attrs);
        b.el(Some(html), "head", &[]);
        let body = b.el(Some(html), "body", &[]);
        b.text(body, "Hello");
        let mut host = ReplayHost::new().with_default_style();
        let (r, _) = summary(&result(rule, &b.build(), &mut host, |_| {}));
        assert_eq!(r, "inapplicable", "{rule}");
    }
}
