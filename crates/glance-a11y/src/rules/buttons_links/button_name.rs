//! button-name: every rendered `<button>` that assistive technology can reach has a name
//! (WCAG 4.1.2). Selected by tag whatever the role attribute (`<button role=link>` included,
//! `<div role=button>` belongs to aria-command-name); disabled buttons are included.
//! any: button-has-visible-text, aria-label, aria-labelledby, non-empty-title,
//! implicit-label, explicit-label, presentational-role.

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, BUTTON_HAS_VISIBLE_TEXT, EXPLICIT_LABEL, IMPLICIT_LABEL,
    NON_EMPTY_TITLE, PRESENTATIONAL_ROLE,
};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "button") && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "button-name",
    applies,
    checks: &[
        BUTTON_HAS_VISIBLE_TEXT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        IMPLICIT_LABEL,
        EXPLICIT_LABEL,
        PRESENTATIONAL_ROLE,
    ],
    after: None,
};
