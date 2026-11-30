//! aria-toggle-field-name: toggle widgets (`checkbox`, `menuitemcheckbox`,
//! `menuitemradio`, `radio`, `switch`, `option`) have a name (WCAG 4.1.2). A `<label>` does
//! not name them, so one associated with a named field sends it to review.
//! any: has-visible-text, aria-label, aria-labelledby, non-empty-title;
//! none: no-implicit-explicit-label.

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, HAS_VISIBLE_TEXT, NO_IMPLICIT_EXPLICIT_LABEL, NON_EMPTY_TITLE,
};
use super::has_exact_role;
use crate::engine::rule::{CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    has_exact_role(
        page,
        n,
        &[
            "checkbox",
            "menuitemcheckbox",
            "menuitemradio",
            "radio",
            "switch",
            "option",
        ],
    )
}

pub const RULE: Rule = Rule {
    id: "aria-toggle-field-name",
    applies,
    checks: &[
        HAS_VISIBLE_TEXT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        NO_IMPLICIT_EXPLICIT_LABEL,
    ],
    after: None,
};
