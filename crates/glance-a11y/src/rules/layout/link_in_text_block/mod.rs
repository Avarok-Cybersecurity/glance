//! link-in-text-block: a link inside running text is told apart from the text by more than
//! colour (WCAG 1.4.1). docs/spec/rules-visual-link-in-text-block.md.
//! Applies to rendered `display: inline` links (role `link`) with text, whose nearest block
//! container is not a flex or grid box and whose own inline text has more characters outside
//! links than inside them, white space collapsed (observed on dense spec prose and on lists
//! of links with punctuation between).
//! any: `link-in-text-block` (colour.rs), `link-in-text-block-style` (here); both relate the
//! block container.

mod colour;
mod overlap;
pub(crate) mod runs;

use crate::aria::has_presentational_children;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::roles::{explicit_role, role};
use crate::facts::text_boxes::{descendants, rendered_text_nodes};
use crate::facts::visibility::is_hidden_for_everyone;
use crate::host::{HostError, Pseudo};
use crate::page::{Page, Style};
use crate::snapshot::NodeId;
use crate::style::Display;

fn is_link(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(page.snapshot().is_element(n) && role(page, n)? == Some("link"))
}

/// Inside an element whose role makes its children presentational (a button, for one):
/// such a link is not tested (observed).
fn in_presentational_children(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    for a in page.snapshot().ancestors(n) {
        if role(page, a)?.is_some_and(has_presentational_children) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The nearest flattened ancestor that is not inline (nor `display: contents`).
pub(super) fn block_of(page: &Page<'_>, n: NodeId) -> Result<Option<NodeId>, HostError> {
    for a in page.snapshot().ancestors(n) {
        let d = page.style(a, Pseudo::None).display()?;
        if !matches!(d, Display::Inline | Display::Contents) {
            return Ok(Some(a));
        }
    }
    Ok(None)
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    // A link given another role in markup is not tested, even where that role is ignored
    // (`role="none"` on a focusable link, observed).
    if !is_link(page, n)?
        || explicit_role(page, n).is_some_and(|r| r != "link")
        || in_presentational_children(page, n)?
        || is_hidden_for_everyone(page, n)?
        || page.style(n, Pseudo::None).display()? != Display::Inline
    {
        return Ok(false);
    }
    let Some(block) = block_of(page, n)? else {
        return Ok(false);
    };
    if rendered_text_nodes(page, n)?.is_empty()
        || matches!(
            page.style(block, Pseudo::None).display()?,
            Display::Flex | Display::Grid
        )
    {
        return Ok(false);
    }
    Ok(runs::counts_around(page, n, block)?.is_some_and(|(outside, inside)| outside > inside))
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
fn distinct(link: Style<'_, '_>, block: Style<'_, '_>) -> Result<bool, HostError> {
    Ok(link.text_decoration_line()? != "none"
        || drawn(link.border_top_width()?, link.border_top_color()?)
        || drawn(link.border_bottom_width()?, link.border_bottom_color()?)
        || (link.outline_style()? != "none" && drawn(link.outline_width()?, link.outline_color()?))
        || link.font_weight()? != block.font_weight()?
        || link.font_style()? != block.font_style()?
        || link.font_size()? != block.font_size()?
        || link.font_family()? != block.font_family()?
        || link.background_image()? != "none")
}

fn style_check(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let block = block_of(page, n)?
        .ok_or_else(|| CheckError::new("Error", "link-in-text-block: no block"))?;
    let pass = distinct(page.style(n, Pseudo::None), page.style(block, Pseudo::None))?;
    // A generated `::before` or `::after` (even `""`, even `display: none`) may be the cue:
    // the style cannot be told (observed: #pseudo-content).
    let pseudo =
        page.generates_content(n, Pseudo::Before)? || page.generates_content(n, Pseudo::After)?;
    let (result, data) = match (pass, pseudo) {
        (true, _) => (Tri::True, serde_json::Value::Null),
        (false, true) => (
            Tri::Undefined,
            serde_json::json!({ "messageKey": "pseudoContent" }),
        ),
        (false, false) => (Tri::False, serde_json::Value::Null),
    };
    Ok(CheckOutcome {
        result,
        data,
        related: alloc::vec![block],
    })
}

/// Every descendant element of the link, for the overlap test.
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
