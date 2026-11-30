//! The background colour under a node's text (docs/spec/rules-visual-color-contrast-1.md
//! § Background colour): the elements painted at the text's sample point, top to bottom, each
//! `background-color` composited until an opaque layer; the canvas is white below them all.
//! A painted box over the text, a background image or gradient, or a replaced element under
//! the text leaves the background unknown, with the reason as the `messageKey`.

use alloc::vec::Vec;

use super::compose::background_color;
use super::foreground::opacity;
use super::pseudo::has_large_pseudo;
use super::sample::sample;
use super::spread::spread;
use super::stack::{fixed_overlapped, stack_at};
use super::subject::Subject;
use crate::css::{Rgba, parse_color};
use crate::engine::rule::CheckError;
use crate::host::{Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Position;

/// The resolved background, or why it could not be resolved.
#[derive(Clone, Debug, PartialEq)]
pub enum Background {
    Color {
        color: Rgba,
        related: Vec<NodeId>,
        /// The walk's layers (raw colour, owner), top to bottom, for the text colour.
        layers: Vec<(Rgba, NodeId)>,
    },
    Unknown {
        key: &'static str,
        related: Vec<NodeId>,
    },
}

const REPLACED: [&str; 8] = [
    "img", "svg", "canvas", "video", "picture", "object", "embed", "iframe",
];

fn is_replaced(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    REPLACED.iter().any(|t| snap.tag(n) == *t)
}

pub(super) fn color_of(v: &str) -> Result<Rgba, CheckError> {
    parse_color(v).map_err(|e| CheckError::new("Error", alloc::format!("color {v:?}: {e:?}")))
}

fn is_ancestor_or_self(page: &Page<'_>, a: NodeId, n: NodeId) -> bool {
    a == n || page.snapshot().ancestors(n).any(|x| x == a)
}

fn covers(outer: Rect, inner: Rect) -> bool {
    outer.x <= inner.x
        && outer.y <= inner.y
        && outer.right() >= inner.right()
        && outer.bottom() >= inner.bottom()
}

enum Step {
    Next,
    Stop,
    Unknown(&'static str, Vec<NodeId>),
}

/// The background walk: layers collected top to bottom.
struct Walk<'s> {
    n: NodeId,
    own: Rect,
    text: Rect,
    scrolled: &'s [NodeId],
    layers: Vec<(Rgba, NodeId)>,
    obscured: bool,
    /// Set when a scroller was scrolled past the text: a layer not holding it obscures.
    scrolled_past: bool,
}

impl Walk<'_> {
    /// A box under the text that is not one of its ancestors.
    fn foreign(&self, page: &Page<'_>, e: NodeId) -> Result<Option<Step>, CheckError> {
        if is_replaced(page, e) {
            return Ok(Some(Step::Unknown("imgNode", alloc::vec![e])));
        }
        let s = page.style(e, Pseudo::None)?;
        let b = page.border_box(e)?;
        if s.position != Position::Static {
            return Ok((!covers(b, self.own)).then(|| Step::Unknown("bgOverlap", Vec::new())));
        }
        let paints =
            !color_of(&s.background_color)?.is_transparent() || s.background_image.trim() != "none";
        Ok((paints && !covers(b, self.text))
            .then(|| Step::Unknown("elmPartiallyObscured", alloc::vec![e])))
    }

    fn step(&mut self, page: &Page<'_>, e: NodeId) -> Result<Step, CheckError> {
        if !is_ancestor_or_self(page, e, self.n)
            && let Some(step) = self.foreign(page, e)?
        {
            return Ok(step);
        }
        // The text's own element counts too: an object's fallback text (x-object-own-text).
        if is_replaced(page, e) {
            return Ok(Step::Unknown("imgNode", alloc::vec![e]));
        }
        let s = page.style(e, Pseudo::None)?;
        let image = s.background_image.trim();
        if image != "none" && !image.is_empty() {
            let key = if image.contains("gradient(") {
                "bgGradient"
            } else {
                "bgImage"
            };
            // The translucent layers above the image are related too (x-related-image).
            let mut related: Vec<NodeId> = self.layers.iter().map(|&(_, l)| l).collect();
            related.push(e);
            return Ok(Step::Unknown(key, related));
        }
        let raw = color_of(&s.background_color)?;
        let c = raw.with_opacity(opacity(page, e)?);
        if !c.is_transparent() {
            self.layers.push((raw, e));
            // The layer must hold the whole text box, not only the sample point: text
            // straddling the top of the page is obscured (x-scrolled-past-edge).
            if self.scrolled_past && !covers(page.border_box(e)?, self.text) {
                let related = self.layers.iter().map(|&(_, l)| l).collect();
                return Ok(Step::Unknown("elmPartiallyObscured", related));
            }
            if c.is_opaque() {
                return Ok(Step::Stop);
            }
        }
        if !self.scrolled_past && self.scrolled.contains(&e) {
            self.obscured = true;
        }
        Ok(Step::Next)
    }
}

/// Walks the painted stack at the sample point.
/// `pseudo` is the `pseudoSizeThreshold` unless `ignorePseudo` is set.
pub fn background(
    page: &Page<'_>,
    n: NodeId,
    subject: Subject,
    pseudo: Option<f64>,
) -> Result<Background, CheckError> {
    let at = sample(page, n, subject)?;
    let stack = stack_at(page, n, at.x, at.y)?;
    let unknown = |key, related| Ok(Background::Unknown { key, related });
    if let Some(threshold) = pseudo {
        for &e in &stack.below {
            if has_large_pseudo(page, e, n, threshold)? {
                return unknown("pseudoContent", alloc::vec![e]);
            }
        }
    }
    if stack.missing {
        return unknown("elmPartiallyObscured", Vec::new());
    }
    let fixed = fixed_overlapped(page, n)?;
    if fixed.unwrap_or(!stack.above.is_empty()) {
        return unknown("bgOverlap", Vec::new());
    }
    if let Some(key) = spread(page, n, subject, &stack, fixed.is_some())? {
        return unknown(key, Vec::new());
    }
    let mut walk = Walk {
        n,
        own: page.border_box(n)?,
        text: at.text,
        scrolled: &stack.scrolled,
        layers: Vec::new(),
        obscured: false,
        scrolled_past: stack.scrolled_past,
    };
    for e in core::iter::once(n).chain(stack.below.iter().copied()) {
        match walk.step(page, e)? {
            Step::Next => {}
            Step::Stop => break,
            Step::Unknown(key, related) => return unknown(key, related),
        }
    }
    // Related are the layers down to the first one opaque under its own opacity; a fade
    // further out lets lower layers show through, and they count for the colour but are not
    // listed (x-opacity-groups).
    let mut listed = walk.layers.len();
    for (i, &(c, e)) in walk.layers.iter().enumerate() {
        if c.with_opacity(page.style(e, Pseudo::None)?.opacity)
            .is_opaque()
        {
            listed = i + 1;
            break;
        }
    }
    let related: Vec<NodeId> = walk.layers[..listed].iter().map(|&(_, e)| e).collect();
    // Text not yet scrolled to is obscured by what paints under its scroller, except the root
    // element's background, which is the canvas everywhere (MDN's sidebar on a white root).
    let snap = page.snapshot();
    if walk.obscured && related.iter().any(|&e| snap.parent(e).is_some()) {
        return unknown("elmPartiallyObscured", related);
    }
    let color = background_color(page, n, &walk.layers)?;
    Ok(Background::Color {
        color,
        related,
        layers: walk.layers,
    })
}
