//! What the table rules count as a cell's content and as a header cell
//! (docs/spec/rules-structure-media-frames-tables.md § Cell content; observed, black-box:
//! conformance/cases/td-has-header/30-32, th-has-data-cells/21-22, td-headers-attr/21).

use alloc::string::String;

use super::name::{aria_label, labelledby_text, text_content};
use super::roles::own_role;
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Elements that are content of a cell even without text (observed: `<img>` with or without
/// `alt`, rendered or not, form controls other than hidden inputs, media, `svg`, `math`;
/// `<picture>`, `<embed>`, `<hr>`, `<br>`, an empty link or label are not).
const VISUAL: [&str; 14] = [
    "img", "input", "select", "button", "textarea", "video", "audio", "canvas", "svg", "object",
    "iframe", "math", "meter", "progress",
];

/// Blank as a script's `trim()` sees it: white space (`&nbsp;` included) and the byte order mark.
pub fn is_blank(s: &str) -> bool {
    s.chars().all(|c| c.is_whitespace() || c == '\u{feff}')
}

/// `textContent` of `n` is not blank, whether or not the text is rendered or hidden from
/// assistive technology.
pub fn has_text(page: &Page<'_>, n: NodeId) -> bool {
    let mut text = String::new();
    text_content(page, n, &mut text);
    !is_blank(&text)
}

fn is_visual(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    let tag = snap.tag(n);
    let visual = VISUAL.iter().any(|v| tag.eq_ignore_ascii_case(v))
        && !(tag.eq_ignore_ascii_case("input")
            && snap
                .attr(n, "type")
                .is_some_and(|t| t.trim().eq_ignore_ascii_case("hidden")));
    Ok(visual || own_role(page, n)? == Some("img"))
}

/// `n` or an element inside it matches `test`.
fn any_inclusive(
    page: &Page<'_>,
    n: NodeId,
    test: &impl Fn(NodeId) -> Result<bool, HostError>,
) -> Result<bool, HostError> {
    let snap = page.snapshot();
    if test(n)? {
        return Ok(true);
    }
    for c in snap.children(n) {
        if snap.is_element(c) && any_inclusive(page, c, test)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A cell has content: text, or a visual element (`aria-label` and `title` do not count).
pub fn has_content(page: &Page<'_>, cell: NodeId) -> Result<bool, HostError> {
    Ok(has_text(page, cell) || any_inclusive(page, cell, &|e| is_visual(page, e))?)
}

/// A header has a label: content, or a non-blank `aria-label` or `aria-labelledby` text on it or
/// on an element inside it (`title` does not count).
pub fn has_label(page: &Page<'_>, cell: NodeId) -> Result<bool, HostError> {
    Ok(has_content(page, cell)?
        || any_inclusive(page, cell, &|e| {
            Ok(aria_label(page, e).is_some() || !labelledby_text(page, e)?.is_empty())
        })?)
}

/// The header role of a cell given by its whole `role` value or by its tag (`own_role`:
/// `role="foo columnheader"` is no role, so a `td` with it is a data cell and a `th` with it a
/// header).
pub fn header_role(page: &Page<'_>, cell: NodeId) -> Result<Option<&'static str>, HostError> {
    Ok(own_role(page, cell)?.filter(|r| matches!(*r, "columnheader" | "rowheader")))
}
