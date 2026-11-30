//! html-xml-lang-mismatch: `lang` and `xml:lang` on the root `<html>` name the same language
//! (WCAG 3.1.1). Applies when both are non-empty and valid and assistive technology can reach
//! the `<html>` (observed). all: xml-lang-mismatch, which
//! passes when their primary subtags match, ignoring ASCII case (regions may differ). Data null.

use super::is_document_html;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::lang::{is_valid_lang, same_primary_subtag};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let valid = |a: &str| snap.attr(n, a).is_some_and(is_valid_lang);
    Ok(is_document_html(page, n)
        && valid("lang")
        && valid("xml:lang")
        && !is_hidden_for_at(page, n)?)
}

fn xml_lang_mismatch(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let lang = snap.attr(n, "lang").unwrap_or_default();
    let xml = snap.attr(n, "xml:lang").unwrap_or_default();
    let same = same_primary_subtag(lang, xml);
    Ok(CheckOutcome::bare(if same {
        Tri::True
    } else {
        Tri::False
    }))
}

pub const RULE: Rule = Rule {
    id: "html-xml-lang-mismatch",
    applies,
    checks: &[Check {
        id: "xml-lang-mismatch",
        evaluate: xml_lang_mismatch,
    }],
    after: None,
};
