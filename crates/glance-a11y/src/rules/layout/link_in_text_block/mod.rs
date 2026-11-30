//! link-in-text-block: a link inside running text is told apart from the text by more than
//! colour (WCAG 1.4.1). docs/spec/rules-visual-link-in-text-block.md.
//! Applies to rendered `display: inline` links (role `link`) with text, whose nearest block
//! container is not a flex or grid box and holds more text outside links than the link holds.
//! any: `link-in-text-block` (colour.rs), `link-in-text-block-style` (here); both relate the
//! block container.

mod colour;

use alloc::string::String;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::roles::role;
use crate::facts::text_boxes::{descendants, rendered_text_nodes};
use crate::facts::visibility::is_hidden_for_everyone;
use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::{Display, StyleRow};

fn is_link(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(page.snapshot().is_element(n) && role(page, n)? == Some("link"))
}

/// The nearest flattened ancestor that is not inline (nor `display: contents`).
pub(super) fn block_of(page: &Page<'_>, n: NodeId) -> Result<Option<NodeId>, HostError> {
    for a in page.snapshot().ancestors(n) {
        let d = page.style(a, Pseudo::None)?.display;
        if !matches!(d, Display::Inline | Display::Contents) {
            return Ok(Some(a));
        }
    }
    Ok(None)
}

/// Rendered text of `n`'s subtree, white space collapsed and trimmed. With `skip_links` (for
/// a block) text inside links, and text inside block-level descendants, is left out.
fn text_of(page: &Page<'_>, n: NodeId, skip_links: bool) -> Result<String, HostError> {
    let snap = page.snapshot();
    let mut raw = String::new();
    for t in rendered_text_nodes(page, n)? {
        let mut in_link = false;
        if skip_links {
            for a in snap.ancestors(t) {
                if is_link(page, a)? {
                    in_link = true;
                    break;
                }
                if a == n {
                    break;
                }
            }
        }
        if !in_link && (!skip_links || block_of(page, t)? == Some(n)) {
            raw.push_str(snap.text(t));
        }
    }
    let mut out = String::new();
    for word in raw.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    Ok(out)
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    if !is_link(page, n)?
        || is_hidden_for_everyone(page, n)?
        || page.style(n, Pseudo::None)?.display != Display::Inline
    {
        return Ok(false);
    }
    let own = text_of(page, n, false)?;
    let Some(block) = block_of(page, n)? else {
        return Ok(false);
    };
    if own.is_empty()
        || matches!(
            page.style(block, Pseudo::None)?.display,
            Display::Flex | Display::Grid
        )
    {
        return Ok(false);
    }
    Ok(text_of(page, block, true)?.chars().count() > own.chars().count())
}

fn nonzero(len: &str) -> bool {
    len.strip_suffix("px")
        .and_then(|v| v.parse::<f64>().ok())
        .is_some_and(|v| v > 0.0)
}

/// A line of some width in a colour that is not fully transparent.
fn drawn(width: &str, colour: &str) -> bool {
    nonzero(width) && crate::css::parse_color(colour).is_ok_and(|c| !c.is_transparent())
}

/// A cue other than colour in the link's own computed style, against its block's. Of the
/// borders only the top and bottom count (observed: a left or right border does not).
fn distinct(link: &StyleRow, block: &StyleRow) -> bool {
    link.text_decoration_line != "none"
        || drawn(&link.border_top_width, &link.border_top_color)
        || drawn(&link.border_bottom_width, &link.border_bottom_color)
        || (link.outline_style != "none" && drawn(&link.outline_width, &link.outline_color))
        || link.font_weight != block.font_weight
        || link.font_style != block.font_style
        || link.font_size != block.font_size
        || link.font_family != block.font_family
        || link.background_image != "none"
}

fn style_check(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let block = block_of(page, n)?
        .ok_or_else(|| CheckError::new("Error", "link-in-text-block: no block"))?;
    let pass = distinct(
        page.style(n, Pseudo::None)?,
        page.style(block, Pseudo::None)?,
    );
    let result = if pass { Tri::True } else { Tri::False };
    Ok(CheckOutcome {
        result,
        data: serde_json::Value::Null,
        related: alloc::vec![block],
    })
}

/// Every descendant element of the link, for the overlap test in colour.rs.
pub(super) fn child_elements(page: &Page<'_>, n: NodeId) -> impl Iterator<Item = NodeId> {
    let snap = page.snapshot();
    descendants(page, n)
        .into_iter()
        .filter(move |&d| snap.is_element(d))
}

pub const RULE: Rule = Rule {
    id: "link-in-text-block",
    applies,
    checks: &[
        Check {
            id: "link-in-text-block",
            evaluate: colour::colour_check,
        },
        Check {
            id: "link-in-text-block-style",
            evaluate: style_check,
        },
    ],
    after: None,
};
