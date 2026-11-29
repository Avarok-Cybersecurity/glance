//! html-lang-valid: the root `<html>` `lang` (and `xml:lang`) name a known language (WCAG
//! 3.1.1). Applies to the root `<html>` when `lang` or `xml:lang` is not empty (white
//! space alone applies, and is invalid).
//! none: valid-lang.

use super::super::checks::VALID_LANG;
use super::is_document_html;
use crate::engine::rule::{CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let set = |a: &str| snap.attr(n, a).is_some_and(|v| !v.is_empty());
    Ok(is_document_html(page, n) && (set("lang") || set("xml:lang")))
}

pub const RULE: Rule = Rule {
    id: "html-lang-valid",
    applies,
    checks: &[VALID_LANG],
    after: None,
};
