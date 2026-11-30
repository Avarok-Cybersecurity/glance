//! input-image-alt: every rendered `<input type=image>` that assistive technology can reach
//! has a text alternative (WCAG 1.1.1, 4.1.2). `type` is matched exactly (observed: `IMAGE`
//! is not covered). `value` does not name it.
//! any: non-empty-alt, aria-label, aria-labelledby, non-empty-title, implicit-label,
//! explicit-label.

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, EXPLICIT_LABEL, IMPLICIT_LABEL, NON_EMPTY_ALT, NON_EMPTY_TITLE,
};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "input")
        && snap.attr(n, "type") == Some("image")
        && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "input-image-alt",
    applies,
    checks: &[
        NON_EMPTY_ALT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        IMPLICIT_LABEL,
        EXPLICIT_LABEL,
    ],
    after: None,
};
