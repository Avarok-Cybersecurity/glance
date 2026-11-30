//! frame-title: every frame has a name (WCAG 4.1.2). Applies to `<iframe>` and `<frame>` that
//! assistive technology can reach and that are not removed from the focus order (a negative
//! `tabindex`). any: non-empty-title, aria-label, aria-labelledby, presentational-role; `name`
//! does not name a frame.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE, PRESENTATIONAL_ROLE};
use super::is_frame;
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::facts::focus::tabindex;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(
        is_frame(page, n)
            && tabindex(page, n).is_none_or(|t| t >= 0)
            && !is_hidden_for_at(page, n)?,
    )
}

pub const RULE: Rule = Rule {
    id: "frame-title",
    applies,
    checks: &[
        NON_EMPTY_TITLE,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        PRESENTATIONAL_ROLE,
    ],
    after: None,
};
