//! valid-lang: `lang` and `xml:lang` inside the page name known languages (WCAG 3.1.2).
//! Applies to elements other than the root `<html>` with either attribute, when assistive
//! technology can reach them. none: valid-lang (an element without text passes).

use super::super::checks::VALID_LANG;
use super::is_document_html;
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let has = snap.attr(n, "lang").is_some() || snap.attr(n, "xml:lang").is_some();
    Ok(snap.is_element(n) && has && !is_document_html(page, n) && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "valid-lang",
    applies,
    checks: &[VALID_LANG],
    after: None,
};
