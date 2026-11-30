//! aria-tab-name: elements with role `tab` have a name (WCAG 4.1.2), inside a tablist or
//! not.
//! any: has-visible-text, aria-label, aria-labelledby, non-empty-title.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, HAS_VISIBLE_TEXT, NON_EMPTY_TITLE};
use super::has_exact_role;
use crate::engine::rule::{CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    has_exact_role(page, n, &["tab"])
}

pub const RULE: Rule = Rule {
    id: "aria-tab-name",
    applies,
    checks: &[
        HAS_VISIBLE_TEXT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
    ],
    after: None,
};
