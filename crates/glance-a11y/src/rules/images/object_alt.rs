//! object-alt: every rendered `<object data>` without fallback content that assistive
//! technology can reach has a text alternative (WCAG 1.1.1). Fallback content is content that
//! gives text (text, an `<img alt>`) and is shown: an object whose data loaded shows the resource,
//! not its content (facts::images::object_shows_fallback). White space alone is not fallback.
//! The MIME type does not matter. any: aria-label, aria-labelledby, non-empty-title, presentational-role.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE, PRESENTATIONAL_ROLE};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::facts::images::object_shows_fallback;
use crate::facts::name::subtree_text;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "object")
        && snap.attr(n, "data").is_some()
        && !is_hidden_for_at(page, n)?
        && (subtree_text(page, n)?.is_empty() || !object_shows_fallback(page, n)?))
}

pub const RULE: Rule = Rule {
    id: "object-alt",
    applies,
    checks: &[
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        PRESENTATIONAL_ROLE,
    ],
    after: None,
};
