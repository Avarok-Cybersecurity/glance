//! aria-tooltip-name: elements with role `tooltip` have a name (WCAG 4.1.2).
//! any: has-visible-text, aria-label, aria-labelledby, non-empty-title.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, HAS_VISIBLE_TEXT, NON_EMPTY_TITLE};
use super::has_exact_role;
use crate::engine::rule::{CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    has_exact_role(page, n, &["tooltip"])
}

pub const RULE: Rule = Rule {
    id: "aria-tooltip-name",
    applies,
    checks: &[
        HAS_VISIBLE_TEXT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
    ],
    after: None,
};
