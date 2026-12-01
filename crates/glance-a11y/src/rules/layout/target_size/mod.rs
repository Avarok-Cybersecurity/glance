//! target-size: pointer targets are at least 24 by 24 CSS px, or spaced so that 24px circles
//! around them do not overlap (WCAG 2.5.8). docs/spec/rules-visual-target-size-1.md and -2.md.
//! Applies to the targets of facts::targets that assistive technology can reach.
//! any: `target-size` (size.rs), `target-offset` (offset.rs). A node whose own `tabindex` is
//! negative and that passes neither check is reported for review rather than as a violation.
//! Fast mode skips the painting analysis (fast.rs).

mod fast;
mod offset;
mod overflow;
mod size;

use alloc::vec::Vec;

use crate::engine::NodeEval;
use crate::engine::rule::{Check, CheckError, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::targets::targets;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let idx = targets(page)?;
    if !page.snapshot().is_element(n) || idx.item(n).is_none_or(|i| idx.items[i as usize].in_text) {
        return Ok(false);
    }
    Ok(!is_hidden_for_at(page, n)?)
}

/// One decimal, as the data reports lengths (`Math.round(x * 10) / 10`).
fn round1(x: f64) -> f64 {
    crate::css::js_round(x * 10.0) / 10.0
}

/// Neither check passed on a target outside the tab order: both become "cannot tell", which
/// makes the node incomplete with its data unchanged (observed: a failed offset is listed
/// beside an undecided size, case 99).
#[expect(
    clippy::ptr_arg,
    reason = "the signature is Rule::after's, which may drop nodes"
)]
fn review_untabbable(page: &Page<'_>, nodes: &mut Vec<NodeEval>) {
    let Ok(idx) = targets(page) else {
        return;
    };
    for ev in nodes.iter_mut() {
        let untabbable = idx
            .item(ev.node)
            .is_some_and(|i| !idx.items[i as usize].tabbable);
        let none_pass = ev.checks.iter().all(|c| c.outcome.result != Tri::True);
        if untabbable && none_pass && !ev.checks.is_empty() {
            for c in ev.checks.iter_mut() {
                c.outcome.result = Tri::Undefined;
            }
        }
    }
}

pub const RULE: Rule = Rule {
    id: "target-size",
    applies,
    checks: &[
        Check {
            id: "target-size",
            evaluate: size::target_size,
        },
        Check {
            id: "target-offset",
            evaluate: offset::target_offset,
        },
    ],
    after: Some(review_untabbable),
};
