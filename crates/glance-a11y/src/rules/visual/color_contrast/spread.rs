//! Text spread over several boxes (wrapped lines, words in a narrow box) is judged at the
//! middle of each: something painting over any of them overlaps it, and a foreign layer under
//! some of them but not others obscures part of it (x-spread-*).

use alloc::vec::Vec;

use super::own_box::shown;
use super::stack::{Stack, stack_at};
use super::subject::Subject;
use crate::engine::rule::CheckError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The boxes under the text, which tell its boxes apart: ancestors included, so a line
/// outside a parent's box differs from one inside it (x-spread-parent).
fn under(stack: &Stack) -> Vec<NodeId> {
    let mut out = stack.below.clone();
    out.sort_unstable();
    out
}

/// The message key the other text boxes give, when their stacks differ from the first box's.
/// `fixed` is set for text in a fixed box, where what paints over the text does not count.
pub fn spread(
    page: &Page<'_>,
    n: NodeId,
    subject: Subject,
    first: &Stack,
    fixed: bool,
) -> Result<Option<&'static str>, CheckError> {
    // The parts that show, the element's own `overflow: hidden` cutting them too (x-clip-tiny-3).
    let points: Vec<(f64, f64)> = shown(page, n, subject)?
        .lines
        .iter()
        .map(|r| (r.x + r.width / 2.0, r.y + r.height / 2.0))
        .collect();
    if points.len() < 2 {
        return Ok(None);
    }
    let base = under(first);
    let mut partial = false;
    for (x, y) in points.into_iter().skip(1) {
        let stack = stack_at(page, n, x, y)?;
        if !fixed && !stack.above.is_empty() {
            return Ok(Some("bgOverlap"));
        }
        partial |= under(&stack) != base;
    }
    Ok(partial.then_some("elmPartiallyObscuring"))
}
