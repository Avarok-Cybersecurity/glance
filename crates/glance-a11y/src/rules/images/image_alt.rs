//! image-alt: every rendered `<img>` that assistive technology can reach has a text
//! alternative or is presentational (WCAG 1.1.1). Applies whatever the role attribute says
//! (`role=button` images are still tested); `aria-hidden` and hidden images are inapplicable.
//! any: has-alt, aria-label, aria-labelledby, non-empty-title, presentational-role;
//! none: alt-space-value.

use super::super::checks::{
    ALT_SPACE_VALUE, ARIA_LABEL, ARIA_LABELLEDBY, HAS_ALT, NON_EMPTY_TITLE, PRESENTATIONAL_ROLE,
};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "img") && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "image-alt",
    applies,
    checks: &[
        HAS_ALT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        PRESENTATIONAL_ROLE,
        ALT_SPACE_VALUE,
    ],
    after: None,
};
