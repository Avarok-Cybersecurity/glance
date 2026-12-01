//! Visible text content: the text a sighted user sees inside an element, read from the
//! flattened tree. Elements not visible on screen are skipped with their subtree; block-level
//! children are set apart by spaces, inline-level ones concatenated, `<br>` gives a space.
//! Collapsed and trimmed. Replaced content (`alt`, `<title>`) is not text content.

use alloc::string::String;

use super::name::{collapse_whitespace, is_inline_level};
use super::visibility::is_visible_on_screen;
use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;

fn push_content(page: &Page<'_>, n: NodeId, out: &mut String) -> Result<(), HostError> {
    let snap = page.snapshot();
    for c in snap.children(n) {
        if !snap.is_element(c) {
            out.push_str(snap.text(c));
        } else if snap.is_html(c, "br") {
            out.push(' ');
        } else if is_visible_on_screen(page, c)? {
            let block = !is_inline_level(page.style(c, Pseudo::None).display()?);
            if block {
                out.push(' ');
            }
            push_content(page, c, out)?;
            if block {
                out.push(' ');
            }
        }
    }
    Ok(())
}

/// The visible text content of `n`'s subtree, collapsed and trimmed.
pub fn visible_text(page: &Page<'_>, n: NodeId) -> Result<String, HostError> {
    let mut out = String::new();
    push_content(page, n, &mut out)?;
    Ok(collapse_whitespace(&out))
}
