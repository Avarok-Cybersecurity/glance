//! area-alt: every linked `<area>` of an image map has a text alternative (WCAG 2.4.4, 4.1.2).
//! Applies to `<area href>` inside a `<map>`, whether or not an image uses the map, rendered
//! or not (observed: a hidden image or map does not exclude), `aria-hidden` included.
//! any: non-empty-alt, aria-label, aria-labelledby, non-empty-title.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_ALT, NON_EMPTY_TITLE};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::images::map_of;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "area") && snap.attr(n, "href").is_some() && map_of(page, n).is_some())
}

pub const RULE: Rule = Rule {
    id: "area-alt",
    applies,
    checks: &[NON_EMPTY_ALT, ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE],
    after: None,
};
