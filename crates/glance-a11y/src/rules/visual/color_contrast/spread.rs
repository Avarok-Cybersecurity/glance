//! Text spread over several boxes (wrapped lines, words in a narrow box) is judged at the
//! middle of each: something painting over any of them overlaps it, and a foreign layer under
//! some of them but not others obscures part of it (x-spread-*).

use alloc::vec::Vec;

use super::sample::text_points;
use super::stack::{Stack, stack_at};
use super::subject::Subject;
use crate::engine::rule::CheckError;
use crate::page::Page;
use crate::snapshot::NodeId;

fn foreign(page: &Page<'_>, n: NodeId, stack: &Stack) -> Vec<NodeId> {
    let snap = page.snapshot();
    let mut out: Vec<NodeId> = stack
        .below
        .iter()
        .copied()
        .filter(|&e| !snap.ancestors(n).any(|a| a == e))
        .collect();
    out.sort_unstable();
    out
}

/// The message key the other text boxes give, when they disagree with the first box's stack.
/// `fixed` is set for text in a fixed box, where what paints over the text does not count.
pub fn spread(
    page: &Page<'_>,
    n: NodeId,
    subject: Subject,
    first: &Stack,
    fixed: bool,
) -> Result<Option<&'static str>, CheckError> {
    let points = text_points(page, n, subject)?;
    if points.len() < 2 {
        return Ok(None);
    }
    let base = foreign(page, n, first);
    let mut partial = false;
    for (x, y) in points.into_iter().skip(1) {
        let stack = stack_at(page, n, x, y)?;
        if !fixed && !stack.above.is_empty() {
            return Ok(Some("bgOverlap"));
        }
        partial |= foreign(page, n, &stack) != base;
    }
    Ok(partial.then_some("elmPartiallyObscuring"))
}
