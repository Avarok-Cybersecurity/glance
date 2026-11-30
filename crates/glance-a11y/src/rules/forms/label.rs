//! label: every rendered text field that assistive technology can reach has a label or another
//! name (WCAG 4.1.2): `<textarea>` and `<input>` except types hidden, button, submit, reset and
//! image (read case-insensitively; unknown types behave as text). Role and `disabled` do not
//! matter. any: implicit-label, explicit-label, aria-label, aria-labelledby, non-empty-title,
//! non-empty-placeholder, presentational-role; none: hidden-explicit-label.

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, EXPLICIT_LABEL, HIDDEN_EXPLICIT_LABEL, IMPLICIT_LABEL,
    NON_EMPTY_PLACEHOLDER, NON_EMPTY_TITLE, PRESENTATIONAL_ROLE,
};
use super::input_of_type;
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Input types that are not fields a label names.
pub(crate) const NOT_LABELLED: [&str; 5] = ["hidden", "button", "submit", "reset", "image"];

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let field = snap.is_html(n, "textarea")
        || (snap.is_html(n, "input") && !input_of_type(page, n, &NOT_LABELLED));
    Ok(field && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "label",
    applies,
    checks: &[
        IMPLICIT_LABEL,
        EXPLICIT_LABEL,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        NON_EMPTY_PLACEHOLDER,
        PRESENTATIONAL_ROLE,
        HIDDEN_EXPLICIT_LABEL,
    ],
    after: None,
};
