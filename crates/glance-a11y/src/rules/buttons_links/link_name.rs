//! link-name: every rendered `<a href>`, HTML or SVG (an SVG `xlink:href` alone is not selected,
//! as observed), that assistive technology can reach has a name (WCAG 2.4.4, 4.1.2), whatever
//! its role attribute. `<a>` without `href`, `<area>` and `role=link`
//! on other elements are left to other rules. any: has-visible-text, aria-label,
//! aria-labelledby, non-empty-title; none: focusable-no-name.

use super::super::checks::{
    ARIA_LABEL, ARIA_LABELLEDBY, FOCUSABLE_NO_NAME, HAS_VISIBLE_TEXT, NON_EMPTY_TITLE,
};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::generated::snapshot_columns::{NS_HTML, NS_SVG};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let link =
        snap.is_element(n) && snap.tag(n) == "a" && matches!(snap.namespace(n), NS_HTML | NS_SVG);
    Ok(link && snap.attr(n, "href").is_some() && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "link-name",
    applies,
    checks: &[
        HAS_VISIBLE_TEXT,
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        FOCUSABLE_NO_NAME,
    ],
    after: None,
};
