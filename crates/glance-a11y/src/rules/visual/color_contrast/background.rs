//! The background colour under a node's text (docs/spec/rules-visual-color-contrast-1.md
//! § Background colour): the elements painted at the text's sample point, top to bottom, each
//! `background-color` composited until an opaque layer; the canvas is white below them all.
//! A painted box over the text, a background image or gradient, or a replaced element under
//! the text leaves the background unknown, with the reason as the `messageKey`.

use alloc::vec::Vec;

use super::foreground::opacity;
use super::pseudo::has_large_pseudo;
use super::sample::sample;
use super::stack::{contains, stack_at};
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
    /// Set when a scroller was scrolled past the text: a layer whose box misses it obscures.
    clip_point: Option<(f64, f64)>,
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
        if e != self.n && is_replaced(page, e) {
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
            return Ok(Step::Unknown(key, alloc::vec![e]));
        }
        let c = color_of(&s.background_color)?.with_opacity(opacity(page, e)?);
        if !c.is_transparent() {
            self.layers.push((c, e));
            if let Some((x, y)) = self.clip_point
                && !contains(page.border_box(e)?, x, y)
            {
                let related = self.layers.iter().map(|&(_, l)| l).collect();
                return Ok(Step::Unknown("elmPartiallyObscured", related));
            }
            if c.is_opaque() {
                return Ok(Step::Stop);
            }
        }
        if self.clip_point.is_none() && self.scrolled.contains(&e) {
            self.obscured = true;
        }
        Ok(Step::Next)
    }
}

/// An in-flow box that comes after the text in tree order yet paints under it because the
/// text sits in a positioned layer: the reference gives up whatever paints in between, even
/// the text's own opaque background (a fixed header over the page's main, cases a10, a11).
/// A float over a later paragraph is not such a layer (Wikipedia's infobox).
fn later_in_flow_below(page: &Page<'_>, n: NodeId, below: &[NodeId]) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    for &e in below {
        if e < n || is_ancestor_or_self(page, e, n) {
            continue;
        }
        if page.style(e, Pseudo::None)?.position != Position::Static {
            continue;
        }
        let shared: Vec<NodeId> = snap.ancestors(e).collect();
        for a in core::iter::once(n).chain(snap.ancestors(n)) {
            if shared.contains(&a) {
                break;
            }
            if page.style(a, Pseudo::None)?.position != Position::Static {
                return Ok(true);
            }
        }
    }
    Ok(false)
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
    if !stack.above.is_empty() || later_in_flow_below(page, n, &stack.below)? {
        return unknown("bgOverlap", Vec::new());
    }
    let mut walk = Walk {
        n,
        own: page.border_box(n)?,
        text: at.text,
        scrolled: &stack.scrolled,
        layers: Vec::new(),
        obscured: false,
        clip_point: stack.scrolled_past.then_some((at.x, at.y)),
    };
    for e in core::iter::once(n).chain(stack.below.iter().copied()) {
        match walk.step(page, e)? {
            Step::Next => {}
            Step::Stop => break,
            Step::Unknown(key, related) => return unknown(key, related),
        }
    }
    let related: Vec<NodeId> = walk.layers.iter().map(|&(_, e)| e).collect();
    // Text not yet scrolled to is obscured by what paints under its scroller, except the root
    // element's background, which is the canvas everywhere (MDN's sidebar on a white root).
    let snap = page.snapshot();
    if walk.obscured && related.iter().any(|&e| snap.parent(e).is_some()) {
        return unknown("elmPartiallyObscured", related);
    }
    let mut color = Rgba::WHITE;
    for (c, _) in walk.layers.iter().rev() {
        color = c.over(color);
    }
    Ok(Background::Color { color, related })
}
