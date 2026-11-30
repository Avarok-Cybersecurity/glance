//! frame-focusable-content: a frame removed from the focus order holds nothing a keyboard user
//! could reach (WCAG 2.1.1). It is judged inside the frame document: it applies to that
//! document's root `<html>` when the frame hosting it, or any frame hosting that one, has a
//! negative `tabindex`. any: frame-focusable-content, which fails when the document holds an
//! element in the sequential focus order other than a nested frame, and passes otherwise
//! (nothing focusable, or only `tabindex=-1` and disabled elements). Data null.
//! Whether the host frames are in the focus order comes from the run (the frame context's
//! `focusable`, combined over ancestor frames by the API layer), and so does whether the frame
//! hosting the document is large enough to show content (the frame context's `size`): a frame
//! too small to show anything is not judged (ACT akn7bn inapplicable 3).

use super::is_frame;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::focus::is_tabbable;
use crate::page::Page;
use crate::rules::document::is_document_html;
use crate::snapshot::NodeId;

/// Applicability, given whether every frame hosting this document is in the focus order.
pub fn applies_in(page: &Page<'_>, n: NodeId, hosts_focusable: bool) -> bool {
    !hosts_focusable && is_document_html(page, n)
}

/// The check: fails when an element other than a frame is in the sequential focus order.
pub fn frame_focusable_content(
    page: &Page<'_>,
    _: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    for n in snap.nodes().filter(|&n| snap.is_element(n)) {
        if !is_frame(page, n) && is_tabbable(page, n)? {
            return Ok(CheckOutcome::bare(Tri::False));
        }
    }
    Ok(CheckOutcome::bare(Tri::True))
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.host_shown() && applies_in(page, n, page.in_focus_order()))
}

pub const RULE: Rule = Rule {
    id: "frame-focusable-content",
    applies,
    checks: &[Check {
        id: "frame-focusable-content",
        evaluate: frame_focusable_content,
    }],
    after: None,
};
