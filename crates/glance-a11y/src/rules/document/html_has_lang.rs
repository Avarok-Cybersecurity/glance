//! html-has-lang: the root `<html>` has a non-empty `lang` (WCAG 3.1.1). Validity is not
//! judged here. Check `has-lang`, option `attributes` (rules.json default `["lang",
//! "xml:lang"]`): passes when `lang` is listed and non-empty after trimming. Another listed
//! attribute (xml:lang) that is non-empty passes only when `lang` is not listed; when it is,
//! the check fails with `messageKey` `noXHTML` (an HTML document needs lang). Otherwise it
//! fails with `noLang`. The option behaviour was observed in the differential suite.

use serde_json::{Value, json};

use super::is_document_html;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(is_document_html(page, n))
}

fn attributes(options: &CheckOptions) -> Result<alloc::vec::Vec<&str>, CheckError> {
    let list = options.get("attributes").and_then(Value::as_array);
    let list =
        list.ok_or_else(|| CheckError::bad_options("has-lang", "`attributes` must be an array"))?;
    list.iter()
        .map(|v| {
            v.as_str().ok_or_else(|| {
                CheckError::bad_options("has-lang", "`attributes` must hold strings")
            })
        })
        .collect()
}

fn has_lang(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let filled = |name: &str| snap.attr(n, name).is_some_and(|v| !v.trim().is_empty());
    let attrs = attributes(options)?;
    let lang_listed = attrs.contains(&"lang");
    if lang_listed && filled("lang") {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let other = attrs.iter().any(|a| *a != "lang" && filled(a));
    match (other, lang_listed) {
        (true, false) => Ok(CheckOutcome::bare(Tri::True)),
        (true, true) => Ok(CheckOutcome::with_data(
            Tri::False,
            json!({ "messageKey": "noXHTML" }),
        )),
        (false, _) => Ok(CheckOutcome::with_data(
            Tri::False,
            json!({ "messageKey": "noLang" }),
        )),
    }
}

pub const RULE: Rule = Rule {
    id: "html-has-lang",
    applies,
    checks: &[Check {
        id: "has-lang",
        evaluate: has_lang,
    }],
    after: None,
};
