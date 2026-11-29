//! Disabled text is not tested (docs/spec/rules-visual-color-contrast-1.md § Applicability item
//! 3): a natively disabled control or anything inside one (a disabled fieldset included), an
//! element with `aria-disabled="true"` or inside one, and a `<label>` whose control is disabled.

use crate::facts::focus::is_disabled;
use crate::facts::ids::element_by_id;
use crate::page::Page;
use crate::snapshot::NodeId;

const LABELABLE: [&str; 7] = [
    "button", "input", "meter", "output", "progress", "select", "textarea",
];

fn aria_disabled(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot()
        .attr(n, "aria-disabled")
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
}

fn is_labelable(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    LABELABLE.iter().any(|t| snap.is_html(n, t))
        && !(snap.is_html(n, "input")
            && snap
                .attr(n, "type")
                .is_some_and(|t| t.trim().eq_ignore_ascii_case("hidden")))
}

/// The control a `<label>` labels: its `for` target, else its first labelable descendant.
fn labeled_control(page: &Page<'_>, label: NodeId) -> Option<NodeId> {
    let snap = page.snapshot();
    if let Some(id) = snap.attr(label, "for") {
        return element_by_id(page, snap.root(label), id).filter(|&c| is_labelable(page, c));
    }
    let mut stack: alloc::vec::Vec<NodeId> = snap.children(label).collect();
    stack.reverse();
    while let Some(c) = stack.pop() {
        if !snap.is_element(c) {
            continue;
        }
        if is_labelable(page, c) {
            return Some(c);
        }
        let mark = stack.len();
        stack.extend(snap.children(c));
        stack[mark..].reverse();
    }
    None
}

/// True when the element's text is disabled text.
pub fn is_disabled_text(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    core::iter::once(n)
        .chain(snap.ancestors(n))
        .filter(|&a| snap.is_element(a))
        .any(|a| {
            is_disabled(page, a)
                || aria_disabled(page, a)
                || (snap.is_html(a, "label")
                    && labeled_control(page, a).is_some_and(|c| is_disabled(page, c)))
        })
}
