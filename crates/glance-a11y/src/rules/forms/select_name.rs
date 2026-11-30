//! select-name: every rendered `<select>` that assistive technology can reach has a label or
//! another name (WCAG 4.1.2), whatever its role; disabled ones included. any: implicit-label,
//! explicit-label, aria-label, aria-labelledby, non-empty-title, presentational-role;
//! none: hidden-explicit-label.

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, EXPLICIT_LABEL, HIDDEN_EXPLICIT_LABEL, IMPLICIT_LABEL,
    NON_EMPTY_TITLE, PRESENTATIONAL_ROLE,
};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "select") && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "select-name",
    applies,
    checks: &[
        IMPLICIT_LABEL,
        EXPLICIT_LABEL,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        PRESENTATIONAL_ROLE,
        HIDDEN_EXPLICIT_LABEL,
    ],
    after: None,
};
