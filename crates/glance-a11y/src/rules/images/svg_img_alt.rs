//! svg-img-alt: every `<svg>` given an image role (`img`, `image`, `graphics-document`,
//! `graphics-symbol`, the role attribute matched exactly) that assistive technology can reach
//! has a name (WCAG 1.1.1).
//! any: svg-non-empty-title, aria-label, aria-labelledby, non-empty-title.
//! `svg-non-empty-title` reads only the first `<title>` child of the svg itself: a title in a
//! `<g>` does not count. It fails with `messageKey` `noTitle` (no such child) or `emptyTitle`
//! (its text is empty or white space).

use alloc::string::String;

use serde_json::json;

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::generated::snapshot_columns::NS_SVG;
use crate::page::Page;
use crate::snapshot::NodeId;

fn is_svg(page: &Page<'_>, n: NodeId, tag: &str) -> bool {
    let snap = page.snapshot();
    snap.is_element(n) && snap.namespace(n) == NS_SVG && snap.tag(n) == tag
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let role = page.snapshot().attr(n, "role");
    Ok(is_svg(page, n, "svg")
        && matches!(
            role,
            Some("img" | "image" | "graphics-document" | "graphics-symbol")
        )
        && !is_hidden_for_at(page, n)?)
}

/// The concatenated data of every text node under `n`, as `textContent`.
fn text_content(page: &Page<'_>, n: NodeId, out: &mut String) {
    let snap = page.snapshot();
    for c in snap.children(n) {
        if snap.is_element(c) {
            text_content(page, c, out);
        } else {
            out.push_str(snap.text(c));
        }
    }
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
