//! role-img-alt: every element given `role="img"` (or `image`) that assistive technology can
//! reach has a name (WCAG 1.1.1). `<img>` belongs to image-alt; an `<svg>` and everything inside one to svg-img-alt.
//! The role attribute must be exactly `img` or `image` (observed: case, padding and token
//! lists are not matched). Inner text does not name it. any: aria-label, aria-labelledby, non-empty-title.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::generated::snapshot_columns::NS_SVG;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let is_svg = |m: NodeId| snap.namespace(m) == NS_SVG && snap.tag(m) == "svg";
    Ok(snap.is_element(n)
        && !snap.is_html(n, "img")
        && !is_svg(n)
        && !snap.ancestors(n).any(is_svg)
        && matches!(snap.attr(n, "role"), Some("img" | "image"))
        && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "role-img-alt",
    applies,
    checks: &[ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE],
    after: None,
};
