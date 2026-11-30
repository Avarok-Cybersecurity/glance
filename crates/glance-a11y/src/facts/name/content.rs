//! Name from content: the flattened-tree children in order, each contributing its own text.
//! Block-level children are set apart by spaces, inline-level ones are concatenated, `<br>`
//! gives a space, and children hidden from assistive technology are skipped unless the walk
//! includes hidden content. `::before`/`::after` content is never read (a deviation).

use alloc::string::String;

use super::{Walk, element_text};
use crate::facts::at::is_hidden_for_at;
use crate::generated::snapshot_columns::{NS_HTML, NS_SVG};
use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Display;

/// Elements whose children are not their name: form controls (their content is their value or
/// options) and `svg` (named by its `<title>`).
pub(crate) fn has_name_content(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    match snap.namespace(n) {
        NS_HTML => !["input", "select", "textarea"].contains(&snap.tag(n)),
        NS_SVG => snap.tag(n) != "svg",
        _ => true,
    }
}

pub(crate) fn is_inline_level(d: Display) -> bool {
    matches!(
        d,
        Display::Inline
            | Display::InlineBlock
            | Display::InlineFlex
            | Display::InlineGrid
            | Display::InlineTable
            | Display::Contents
    )
}

/// The concatenated text of `n`'s children, uncollapsed.
pub(crate) fn content(page: &Page<'_>, n: NodeId, walk: Walk) -> Result<String, HostError> {
    let snap = page.snapshot();
    let mut out = String::new();
    for c in snap.children(n) {
        if Some(c) == walk.skip || (!walk.include_hidden && is_hidden_for_at(page, c)?) {
            continue;
        }
        if !snap.is_element(c) {
            out.push_str(snap.text(c));
        } else if snap.is_html(c, "br") {
            out.push(' ');
        } else {
            let text = element_text(page, c, walk.child())?;
            if is_inline_level(page.style(c, Pseudo::None)?.display) {
                out.push_str(&text);
            } else {
                out.push(' ');
                out.push_str(&text);
                out.push(' ');
            }
        }
    }
    Ok(out)
}
