//! aria-progressbar-name: elements with role `progressbar` have a name (WCAG 1.1.1);
//! content does not count, and a native `<progress>` is selected only with the role.
//! any: aria-label, aria-labelledby, non-empty-title.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE};
use super::has_exact_role;
use crate::engine::rule::{CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    has_exact_role(page, n, &["progressbar"])
}

pub const RULE: Rule = Rule {
    id: "aria-progressbar-name",
    applies,
    checks: &[ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE],
    after: None,
};
