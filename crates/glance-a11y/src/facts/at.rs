//! Visible to assistive technology (docs/spec/concepts-visibility.md section 2): not hidden for
//! everyone, no `aria-hidden="true"` on the element or a flattened-tree ancestor (an
//! `aria-hidden="false"` descendant cannot undo it), and not inert (an `inert` subtree, or
//! content a modal dialog blocks).

use super::cache::memo;
use super::visibility::is_hidden_for_everyone;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// `aria-hidden` holds the ARIA `true` token (trimmed, ASCII case-insensitive).
pub fn has_aria_hidden_true(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot()
        .attr(n, "aria-hidden")
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
}

/// Inert: the element or a flattened-tree ancestor has the `inert` attribute, or a modal
/// dialog blocks it (differential cases aria-hidden-focus/21, aria-valid-attr/17).
pub fn is_inert(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    core::iter::once(n)
        .chain(snap.ancestors(n))
        .any(|a| snap.attr(a, "inert").is_some())
        || is_blocked_by_modal(page, n)
}

/// A modal element (`:modal`) is open and `n` is neither it nor inside it, so the browser
/// makes `n` inert (HTML "blocked by a modal dialog"). Not judged in a document holding a frame
/// element, rendered or not: there nothing counts as blocked, so a frame beside an open modal
/// is still tested (differential document-title/21-26, aria-hidden-focus/26, frames/17).
pub fn is_blocked_by_modal(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    let modals = page.facts().modals.get_or_init(|| {
        let frame = |m: NodeId| snap.is_html(m, "iframe") || snap.is_html(m, "frame");
        if snap.nodes().any(frame) {
            return alloc::vec::Vec::new();
        }
        snap.nodes().filter(|&m| snap.is_modal(m)).collect()
    });
    !modals.is_empty()
        && !modals
            .iter()
            .any(|&m| m == n || snap.ancestors(n).any(|a| a == m))
}

/// Hidden from assistive technology: the negation of section 2. Text nodes follow their parent.
pub fn is_hidden_for_at(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    memo(&page.facts().hidden_for_at[n.idx()], || {
        if is_hidden_for_everyone(page, n)? {
            return Ok(true);
        }
        let snap = page.snapshot();
        Ok(is_inert(page, n)
            || core::iter::once(n)
                .chain(snap.ancestors(n))
                .filter(|&a| snap.is_element(a))
                .any(|a| has_aria_hidden_true(page, a)))
    })
    .copied()
}

/// In the accessibility tree (section 2).
pub fn is_visible_to_screen_readers(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(!is_hidden_for_at(page, n)?)
}
