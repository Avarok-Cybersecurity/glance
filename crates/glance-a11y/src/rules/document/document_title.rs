//! document-title: the document has a non-empty title (WCAG 2.4.2).
//! Applies to the root `<html>`; `doc-has-title` passes when `document.title` (already
//! whitespace-collapsed and trimmed by the browser) is non-empty. Data null.

use super::applies;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::page::Page;
use crate::snapshot::NodeId;

fn doc_has_title(page: &Page<'_>, _: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let has = !page.snapshot().document_title().is_empty();
    Ok(CheckOutcome::bare(if has { Tri::True } else { Tri::False }))
}

pub const RULE: Rule = Rule {
    id: "document-title",
    applies,
    checks: &[Check {
        id: "doc-has-title",
        evaluate: doc_has_title,
    }],
    after: None,
};
