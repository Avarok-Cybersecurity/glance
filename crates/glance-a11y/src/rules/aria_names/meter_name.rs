//! aria-meter-name: elements with role `meter` have a name (WCAG 1.1.1); content does
//! not name a meter, and a native `<meter>` without the role is not selected.
//! any: aria-label, aria-labelledby, non-empty-title.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE};
use super::has_exact_role;
use crate::engine::rule::{CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    has_exact_role(page, n, &["meter"])
}

pub const RULE: Rule = Rule {
    id: "aria-meter-name",
    applies,
    checks: &[ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE],
    after: None,
};
