//! The background colour under a node's text (docs/spec/rules-visual-color-contrast-1.md
//! § Background colour): the elements painted at the text's sample point, top to bottom, each
//! `background-color` composited until an opaque layer; the canvas is white below them all.
//! A painted box over the text, a background image or gradient, or a replaced element under
//! the text leaves the background unknown, with the reason as the `messageKey`.

use alloc::vec::Vec;

use super::foreground::opacity;
use super::stack::stack_at;
use super::subject::{Subject, text_rects};
use crate::css::{Rgba, parse_color};
use crate::engine::rule::CheckError;
use crate::host::{Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::{Overflow, Position};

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

fn center(r: Rect) -> (f64, f64) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// Where the text is sampled, and the text box the point lies in.
struct Sample {
    x: f64,
    y: f64,
    text: Rect,
}

/// The part of `r` that no `overflow: hidden|clip` ancestor of `n` cuts away.
fn visible_part(page: &Page<'_>, n: NodeId, r: Rect) -> Result<Option<Rect>, CheckError> {
    let (mut x0, mut y0, mut x1, mut y1) = (r.x, r.y, r.right(), r.bottom());
    for a in page.snapshot().ancestors(n) {
        let s = page.style(a, Pseudo::None)?;
        let clips = |o: Overflow| matches!(o, Overflow::Hidden | Overflow::Clip);
        if !(clips(s.overflow_x) || clips(s.overflow_y)) {
            continue;
        }
        let b = page.border_box(a)?;
        if clips(s.overflow_x) {
            (x0, x1) = (x0.max(b.x), x1.min(b.right()));
        }
        if clips(s.overflow_y) {
            (y0, y1) = (y0.max(b.y), y1.min(b.bottom()));
        }
    }
    Ok((x1 > x0 && y1 > y0).then_some(Rect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    }))
}

/// The middle of the visible part of the first text box that has one (of the control's box).
fn sample(page: &Page<'_>, n: NodeId, subject: Subject) -> Result<Sample, CheckError> {
    let rects = match subject {
        Subject::Text => text_rects(page, n)?,
        Subject::Control => alloc::vec![page.border_box(n)?],
    };
    let rects: Vec<Rect> = rects
        .into_iter()
        .filter(|r| r.width > 0.0 && r.height > 0.0)
        .collect();
    for &r in &rects {
        if let Some(v) = visible_part(page, n, r)? {
            let (x, y) = center(v);
            return Ok(Sample { x, y, text: r });
        }
    }
    let r = match rects.first() {
        Some(&r) => r,
        None => page.border_box(n)?,
    };
    let (x, y) = center(r);
    Ok(Sample { x, y, text: r })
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
            if c.is_opaque() {
                return Ok(Step::Stop);
            }
        }
        if self.scrolled.contains(&e) {
            self.obscured = true;
        }
        Ok(Step::Next)
    }
}

/// Walks the painted stack at the sample point.
pub fn background(page: &Page<'_>, n: NodeId, subject: Subject) -> Result<Background, CheckError> {
    let at = sample(page, n, subject)?;
    let stack = stack_at(page, n, at.x, at.y)?;
    let unknown = |key, related| Ok(Background::Unknown { key, related });
    if stack.missing {
        return unknown("elmPartiallyObscured", Vec::new());
    }
    if !stack.above.is_empty() {
        return unknown("bgOverlap", Vec::new());
    }
    let mut walk = Walk {
        n,
        own: page.border_box(n)?,
        text: at.text,
        scrolled: &stack.scrolled,
        layers: Vec::new(),
        obscured: false,
    };
    for e in core::iter::once(n).chain(stack.below.iter().copied()) {
        match walk.step(page, e)? {
            Step::Next => {}
            Step::Stop => break,
            Step::Unknown(key, related) => return unknown(key, related),
        }
    }
    let related: Vec<NodeId> = walk.layers.iter().map(|&(_, e)| e).collect();
    if walk.obscured {
        return unknown("elmPartiallyObscured", related);
    }
    let mut color = Rgba::WHITE;
    for (c, _) in walk.layers.iter().rev() {
        color = c.over(color);
    }
    Ok(Background::Color { color, related })
}
