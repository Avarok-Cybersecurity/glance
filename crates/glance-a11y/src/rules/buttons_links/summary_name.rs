//! summary-name: the first `<summary>` child of a `<details>`, rendered and reachable by
//! assistive technology, has a name (WCAG 4.1.2), whatever its role attribute. Later summaries
//! and a summary outside details are not selected. any: has-visible-text, aria-label,
//! aria-labelledby, non-empty-title.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, HAS_VISIBLE_TEXT, NON_EMPTY_TITLE};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::facts::focus::is_first_summary;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "summary")
        && is_first_summary(page, n)
        && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "summary-name",
    applies,
    checks: &[
        HAS_VISIBLE_TEXT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
    ],
    after: None,
};
