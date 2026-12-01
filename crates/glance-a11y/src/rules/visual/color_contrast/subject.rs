//! Which nodes color-contrast tests (docs/spec/rules-visual-color-contrast-1.md § Applicability):
//! elements that own text, and form controls that show a value, when the text is painted
//! somewhere on the page, not disabled and not made only of punctuation or emoji.

use alloc::string::String;

use super::control::input_shows_text;
use super::disabled::is_disabled_text;
use super::px;
use super::stack::is_scroller;
use super::text::{TextClass, classify, own_text, owns_text};
use crate::facts::at::is_inert;
use crate::facts::text_boxes::descendants;
use crate::facts::visibility::{
    has_own_box, hides_as_tiny_box, hides_overflow, is_visible_on_screen,
};
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;

/// What kind of text an applicable node shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// An element with its own text nodes.
    Text,
    /// `input`, `textarea` or `select`: the control paints its value inside its own box.
    Control,
}

/// The node's subject kind, from the snapshot alone.
pub fn subject(page: &Page<'_>, n: NodeId) -> Option<Subject> {
    let snap = page.snapshot();
    if !snap.is_element(n) {
        return None;
    }
    let has_option = || {
        descendants(page, n)
            .into_iter()
            .any(|o| snap.is_html(o, "option"))
    };
    if (snap.is_html(n, "input") && input_shows_text(page, n))
        || snap.is_html(n, "textarea")
        || (snap.is_html(n, "select") && has_option())
    {
        return Some(Subject::Control);
    }
    owns_text(page, n).then_some(Subject::Text)
}

/// The text the node shows: its own text, a control's value, a select's chosen option.
pub fn shown_text(page: &Page<'_>, n: NodeId, subject: Subject) -> String {
    let snap = page.snapshot();
    match subject {
        Subject::Text => own_text(page, n),
        Subject::Control if snap.is_html(n, "select") => {
            let options: alloc::vec::Vec<NodeId> = descendants(page, n)
                .into_iter()
                .filter(|&o| snap.is_html(o, "option"))
                .collect();
            let chosen = options
                .iter()
                .find(|&&o| snap.selected(o))
                .or(options.first());
            chosen.map_or_else(String::new, |&o| {
                descendants(page, o)
                    .into_iter()
                    .filter(|&t| !snap.is_element(t))
                    .map(|t| snap.text(t))
                    .collect()
            })
        }
        Subject::Control => String::from(snap.value(n).unwrap_or("")),
    }
}

/// The client rects of the node's own text nodes.
pub fn text_rects(page: &Page<'_>, n: NodeId) -> Result<alloc::vec::Vec<Rect>, HostError> {
    let snap = page.snapshot();
    let mut out = alloc::vec::Vec::new();
    for c in snap.children(n).filter(|&c| !snap.is_element(c)) {
        if !snap.text(c).trim().is_empty() {
            out.extend_from_slice(page.text_rects(c)?);
        }
    }
    Ok(out)
}

/// A text rect that overlaps the element's own border box and that no `overflow: hidden` box,
/// the element's own included, cuts away. Text wholly outside its own box is not painted
/// there, even on screen; text inside it is, even above or left of the page origin, as long
/// as the box reaches the screen (x-text-outside-own-box, x-text-before-origin-in-box,
/// x-rotated-text-before-origin). A scroll container's own box stretches over what it scrolls
/// to (x-own-scroll-area).
fn rect_painted(page: &Page<'_>, n: NodeId, r: Rect) -> Result<bool, HostError> {
    let snap = page.snapshot();
    let mut own = page.border_box(n)?;
    if is_scroller(page, n)? {
        let s = page.scroll(n)?;
        own.x -= s.scroll_left;
        own.y -= s.scroll_top;
        own.width = own.width.max(s.scroll_width);
        own.height = own.height.max(s.scroll_height);
    }
    let overlaps =
        r.x < own.right() && r.right() > own.x && r.y < own.bottom() && r.bottom() > own.y;
    if r.width <= 0.0 || r.height <= 0.0 || !overlaps {
        return Ok(false);
    }
    for a in core::iter::once(n).chain(snap.ancestors(n)) {
        let s = page.style(a, Pseudo::None);
        let clips = hides_overflow;
        if !(clips(s.overflow_x()?) || clips(s.overflow_y()?)) {
            continue;
        }
        let b = page.border_box(a)?;
        // A tiny hidden-overflow box hides its text however it overlaps (probed: x-clip-tiny;
        // `clip` or one axis does not: x-clip-tiny-clip, -overflow-x-only). The element's own
        // overflow clips its own text too.
        if hides_as_tiny_box(s, b)? {
            return Ok(false);
        }
        let out_x = r.x >= b.right() || r.right() <= b.x;
        let out_y = r.y >= b.bottom() || r.bottom() <= b.y;
        if (clips(s.overflow_x()?) && out_x) || (clips(s.overflow_y()?) && out_y) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// True when the node's text is painted somewhere on the page: the element is on screen, has a
/// box of its own, and its last text node has a box that no `overflow: hidden` ancestor cuts away (a wrapped text
/// node counts when any of its lines shows; with several text nodes the last one decides, as
/// the observed three-line case shows).
pub fn text_is_painted(page: &Page<'_>, n: NodeId, subject: Subject) -> Result<bool, HostError> {
    if !is_visible_on_screen(page, n)? {
        return Ok(false);
    }
    if subject == Subject::Control {
        return Ok(true);
    }
    // Text owned by an element with no box of its own (`display: contents`, no computed
    // style) is never tested, though its text nodes are laid out (probed: x-display-contents-*).
    if !has_own_box(page, n)? {
        return Ok(false);
    }
    let style = page.style(n, Pseudo::None);
    if px(style.font_size()?).is_some_and(|v| v <= 0.0) {
        return Ok(false);
    }
    let snap = page.snapshot();
    let last = snap
        .children(n)
        .filter(|&c| !snap.is_element(c) && !snap.text(c).trim().is_empty())
        .last();
    let Some(last) = last else {
        return Ok(false);
    };
    if in_closed_details(page, last) {
        return Ok(false);
    }
    // A box painted as nothing has no text box to place; its text applies (x-scale-zero).
    if collapsed_box(page, n)?.is_some_and(|b| b.width <= 0.0 || b.height <= 0.0) {
        return Ok(true);
    }
    for &r in page.text_rects(last)? {
        if rect_painted(page, n, r)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A box laid out with a size that paints as under a pixel either way, as `transform:
/// scale(0.04)` or a `0.5px` width makes it: incomplete, with no message key (probed:
/// x-scale-zero, x-collapsed-subpixel). The box, when it is one.
pub fn collapsed_box(page: &Page<'_>, n: NodeId) -> Result<Option<Rect>, HostError> {
    let s = page.style(n, Pseudo::None);
    if s.display()? == crate::style::Display::Inline {
        return Ok(None);
    }
    let sized = |v: &str| px(v).is_some_and(|v| v > 0.0);
    let b = page.border_box(n)?;
    Ok((sized(s.width()?) && sized(s.height()?) && (b.width < 1.0 || b.height < 1.0)).then_some(b))
}

/// True when the node sits in a closed `details` outside its first `summary` child: laid out,
/// so it has boxes, but never painted (probed: x-details-closed).
pub fn in_closed_details(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    let mut child = n;
    while let Some(parent) = snap.parent(child) {
        if snap.is_html(parent, "details") && snap.attr(parent, "open").is_none() {
            let summary = snap.children(parent).find(|&c| snap.is_html(c, "summary"));
            if summary != Some(child) {
                return true;
            }
        }
        child = parent;
    }
    false
}

/// The rule's applicability: a subject, not disabled, with text worth judging, painted.
pub fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let Some(subject) = subject(page, n) else {
        return Ok(false);
    };
    if is_disabled_text(page, n) || is_inert(page, n) {
        return Ok(false);
    }
    let class = classify(&shown_text(page, n, subject));
    let worth = match class {
        TextClass::NotText => false,
        TextClass::Empty => subject == Subject::Control,
        TextClass::Symbols | TextClass::Text => true,
    };
    if !worth {
        return Ok(false);
    }
    // A hidden control still applies: the check passes it as `hidden` (probed: x-hidden-*).
    Ok(subject == Subject::Control || text_is_painted(page, n, subject)?)
}
