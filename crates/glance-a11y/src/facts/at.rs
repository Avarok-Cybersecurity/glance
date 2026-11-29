//! Visible to assistive technology (docs/spec/concepts-visibility.md section 2): not hidden for
//! everyone, no `aria-hidden="true"` on the element or a flattened-tree ancestor (an
//! `aria-hidden="false"` descendant cannot undo it), and not inside an `inert` subtree.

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

/// The element or a flattened-tree ancestor has the `inert` attribute.
pub fn is_inert(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    core::iter::once(n)
        .chain(snap.ancestors(n))
        .any(|a| snap.attr(a, "inert").is_some())
}

/// Hidden from assistive technology: the negation of section 2. Text nodes follow their parent.
pub fn is_hidden_for_at(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    memo(&page.facts().hidden_for_at[n.idx()], || {
        if is_hidden_for_everyone(page, n)? {
            return Ok(true);
        }
        let snap = page.snapshot();
        Ok(core::iter::once(n)
            .chain(snap.ancestors(n))
            .filter(|&a| snap.is_element(a))
            .any(|a| has_aria_hidden_true(page, a) || snap.attr(a, "inert").is_some()))
    })
    .copied()
}

/// In the accessibility tree (section 2).
pub fn is_visible_to_screen_readers(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(!is_hidden_for_at(page, n)?)
}
