//! svg-img-alt: every `<svg>` given an image role (`img`, `image`, `graphics-document`,
//! `graphics-symbol`, the role attribute matched exactly), and every element inside an svg with
//! `img`, `image` or `graphics-symbol`, that assistive technology can reach has a name (WCAG
//! 1.1.1).
//! any: svg-non-empty-title, aria-label, aria-labelledby, non-empty-title.
//! `svg-non-empty-title` reads only the first `<title>` child of the svg itself: a title in a
//! `<g>` does not count. It fails with `messageKey` `noTitle` (no such child) or `emptyTitle`
//! (its text is empty or white space).

use alloc::string::String;

use serde_json::json;

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::name::text_content;
use crate::generated::snapshot_columns::NS_SVG;
use crate::page::Page;
use crate::snapshot::NodeId;

fn is_svg(page: &Page<'_>, n: NodeId, tag: &str) -> bool {
    let snap = page.snapshot();
    snap.is_element(n) && snap.namespace(n) == NS_SVG && snap.tag(n) == tag
}

/// An `<svg>` with any of the four roles, or any element inside an `<svg>` (an SVG shape or
/// group, or HTML in a `foreignObject`) with `img`, `image` or `graphics-symbol` (observed: a
/// `<circle role=graphics-symbol>` applies, a `<g role=graphics-document>` does not).
fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let in_svg = || snap.ancestors(n).any(|a| is_svg(page, a, "svg"));
    let role_applies = match snap.attr(n, "role") {
        Some("graphics-document") => is_svg(page, n, "svg"),
        Some("img" | "image" | "graphics-symbol") => is_svg(page, n, "svg") || in_svg(),
        _ => false,
    };
    Ok(role_applies && !is_hidden_for_at(page, n)?)
}

fn svg_non_empty_title(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let Some(title) = snap.children(n).find(|&c| is_svg(page, c, "title")) else {
        return Ok(CheckOutcome::with_data(
            Tri::False,
            json!({ "messageKey": "noTitle" }),
        ));
    };
    let mut text = String::new();
    text_content(page, title, &mut text);
    Ok(if text.trim().is_empty() {
        CheckOutcome::with_data(Tri::False, json!({ "messageKey": "emptyTitle" }))
    } else {
        CheckOutcome::bare(Tri::True)
    })
}

pub const RULE: Rule = Rule {
    id: "svg-img-alt",
    applies,
    checks: &[
        Check {
            id: "svg-non-empty-title",
            evaluate: svg_non_empty_title,
        },
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
    ],
    after: None,
};
