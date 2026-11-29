//! aria-hidden-body: the document's `body` is not hidden from assistive technology with
//! `aria-hidden` (rules-aria-hidden.md). Selected whether or not it has the attribute.
//! any: aria-hidden-body.

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::has_aria_hidden_true;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "body"))
}

fn evaluate(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    Ok(CheckOutcome::bare(if has_aria_hidden_true(page, n) {
        Tri::False
    } else {
        Tri::True
    }))
}

pub const RULE: Rule = Rule {
    id: "aria-hidden-body",
    applies,
    checks: &[Check {
        id: "aria-hidden-body",
        evaluate,
    }],
    after: None,
};
