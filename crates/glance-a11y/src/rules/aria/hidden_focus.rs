//! aria-hidden-focus: content hidden with `aria-hidden="true"` holds nothing in the tab order
//! (rules-aria-hidden.md). Only the outermost element whose `aria-hidden` is exactly `true`
//! (case-sensitive) is selected; its subtree, itself and shadow content included, is searched.
//! all: focusable-modal-open, focusable-disabled, focusable-not-tabbable.

use alloc::vec::Vec;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::focus::{can_be_disabled, is_tabbable};
use crate::facts::visibility::is_visible_on_screen;
use crate::page::Page;
use crate::snapshot::NodeId;

fn hidden_exactly(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot().attr(n, "aria-hidden") == Some("true")
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_element(n)
        && hidden_exactly(page, n)
        && !snap.ancestors(n).any(|a| hidden_exactly(page, a)))
}

/// The tabbable elements of `n`'s flattened subtree, `n` first, in tree order.
fn tabbable_in(page: &Page<'_>, n: NodeId, out: &mut Vec<NodeId>) -> Result<(), CheckError> {
    if is_tabbable(page, n)? {
        out.push(n);
    }
    for c in page.snapshot().children(n) {
        tabbable_in(page, c, out)?;
    }
    Ok(())
}

fn tabbable(page: &Page<'_>, n: NodeId) -> Result<Vec<NodeId>, CheckError> {
    let mut out = Vec::new();
    tabbable_in(page, n, &mut out)?;
    Ok(out)
}

/// An element anywhere (the hidden subtree included) that is visible on screen and is an open
/// `<dialog>`, has `role` exactly `dialog`, or has `aria-modal` exactly `true` whatever its
/// role (cases 22-29, 35, 40-43). `alertdialog` alone does not count (case 41).
fn dialog_open(page: &Page<'_>) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    for d in snap.nodes() {
        let dialog = (snap.is_html(d, "dialog") && snap.attr(d, "open").is_some())
            || snap.attr(d, "role") == Some("dialog")
            || snap.attr(d, "aria-modal") == Some("true");
        if dialog && is_visible_on_screen(page, d)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn outcome(failing: Tri, related: Vec<NodeId>) -> CheckOutcome {
    let mut o = CheckOutcome::bare(if related.is_empty() {
        Tri::True
    } else {
        failing
    });
    o.related = related;
    o
}

fn modal_open(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    if !dialog_open(page)? {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    Ok(outcome(Tri::Undefined, tabbable(page, n)?))
}

/// The tabbable elements that can (or cannot) be disabled; none while a dialog is open, when
/// focusable-modal-open asks for review instead.
fn by_kind(page: &Page<'_>, n: NodeId, disableable: bool) -> Result<CheckOutcome, CheckError> {
    if dialog_open(page)? {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let found: Vec<NodeId> = tabbable(page, n)?
        .into_iter()
        .filter(|&e| can_be_disabled(page, e) == disableable)
        .collect();
    let snap = page.snapshot();
    // A focus handler may move focus away, so when every element found has one the check
    // cannot tell (case 44).
    let failing = if found.iter().all(|&e| snap.attr(e, "onfocus").is_some()) {
        Tri::Undefined
    } else {
        Tri::False
    };
    Ok(outcome(failing, found))
}

pub const RULE: Rule = Rule {
    id: "aria-hidden-focus",
    applies,
    checks: &[
        Check {
            id: "focusable-modal-open",
            evaluate: modal_open,
        },
        Check {
            id: "focusable-disabled",
            evaluate: |p, n, _| by_kind(p, n, true),
        },
        Check {
            id: "focusable-not-tabbable",
            evaluate: |p, n, _| by_kind(p, n, false),
        },
    ],
    after: None,
};
