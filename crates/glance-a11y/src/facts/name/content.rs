//! Name from content: the flattened-tree children in order, each contributing its own text.
//! Block-level children are set apart by spaces, inline-level ones are concatenated, `<br>`
//! gives a space, and children hidden from assistive technology are skipped unless the walk
//! includes hidden content. `::before`/`::after` content is never read (a deviation).

use alloc::string::String;

use super::{Walk, element_text};
use crate::aria::{has_presentational_children, is_name_from_content};
use crate::facts::at::is_hidden_for_at;
use crate::facts::roles::own_role;
use crate::generated::snapshot_columns::{NS_HTML, NS_MATHML, NS_SVG};
use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Display;

/// False when the element being named takes no name from its content: its own role (one role
/// token) has presentational children and is not named from content, as `img` or `slider`
/// (observed; several tokens, or the role on a descendant, change nothing).
pub(crate) fn root_content_names(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(!own_role(page, n)?
        .is_some_and(|r| has_presentational_children(r) && !is_name_from_content(r)))
}

/// Elements whose children are not their name: form controls (their content is their value or
/// options), `svg` (named by its `<title>`) and the MathML `math` root (observed:
/// conformance/cases/button-name/71-math-content.html).
pub(crate) fn has_name_content(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    match snap.namespace(n) {
        NS_HTML => !["input", "select", "textarea"].contains(&snap.tag(n)),
        NS_SVG => snap.tag(n) != "svg",
        NS_MATHML => snap.tag(n) != "math",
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

/// A control skipped inside its own label's text. With `own_label` it still contributes its
/// `aria-label`, or else its `title`, and nothing else (no content, no `aria-labelledby`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Skip {
    pub node: NodeId,
    pub own_label: bool,
}

/// `aria-label`, or else `title`, trimmed; `""` when neither gives text.
fn own_label<'a>(page: &Page<'a>, n: NodeId) -> &'a str {
    let title = page.snapshot().attr(n, "title").map(str::trim);
    super::aria_label(page, n).or(title).unwrap_or("")
}

/// The concatenated text of `n`'s children, uncollapsed.
pub(crate) fn content(page: &Page<'_>, n: NodeId, walk: Walk) -> Result<String, HostError> {
    let snap = page.snapshot();
    let mut out = String::new();
    for c in snap.children(n) {
        let skipped = walk.skip.filter(|s| s.node == c);
        if skipped.is_some_and(|s| !s.own_label)
            || (!walk.include_hidden && is_hidden_for_at(page, c)?)
        {
            continue;
        }
        if !snap.is_element(c) {
            out.push_str(snap.text(c));
        } else if snap.is_html(c, "br") {
            out.push(' ');
        } else {
            let text = match skipped {
                Some(_) => String::from(own_label(page, c)),
                None => element_text(page, c, walk.child())?,
            };
            if is_inline_level(page.style(c, Pseudo::None).display()?) {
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

/// `aria-label` is white space only. On any element but the one being named it still
/// replaces the content, giving no text (observed, black-box: conformance/cases/label/
/// 70-blank-aria-label.html, button-name/70-blank-aria-label.html).
pub(crate) fn blank_aria_label(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot()
        .attr(n, "aria-label")
        .is_some_and(|l| !l.is_empty() && l.trim().is_empty())
}
