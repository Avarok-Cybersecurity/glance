//! Hidden and visible (docs/spec/concepts-visibility.md): "hidden for everyone" (section 1) and
//! "visible on screen" (section 3). Visibility to assistive technology (section 2) is in
//! `facts::at`.

use super::cache::memo;
use super::images::area_proxy;
use crate::host::{HostError, Pseudo, Rect};
use crate::page::{Page, Style};
use crate::snapshot::NodeId;
use crate::style::{ContentVisibility, Display, Overflow, Position, Visibility};

/// True when the node is not rendered at all (section 1). Text nodes follow their parent. An
/// `<area>` (which the UA style sheet never displays) follows the image that uses its map, or
/// the map itself when no image does (the observed matrix: an area of a displayed map is
/// rendered).
pub fn is_hidden_for_everyone(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    if !snap.is_element(n) {
        return match snap.parent(n) {
            Some(p) => Ok(is_hidden_for_everyone(page, p)?
                || page.style(p, Pseudo::None).content_visibility()? == ContentVisibility::Hidden),
            None => Ok(false),
        };
    }
    if let Some(proxy) = area_proxy(page, n) {
        return is_hidden_for_everyone(page, proxy);
    }
    let own = page.style(n, Pseudo::None);
    // `hidden` and `collapse` hide; an element with no computed style is not hidden by it.
    let hidden = matches!(own.visibility()?, Visibility::Hidden | Visibility::Collapse);
    Ok(hidden || excluded(page, n)?)
}

/// True when the element and its whole subtree are skipped: `display: none` on it or a
/// flattened ancestor, `content-visibility: hidden` on an ancestor, closed `<details>` content
/// other than its first summary, or content of a `<dialog>` that is not open. Visibility is not
/// inherited this way: a descendant may set `visibility: visible` again.
fn excluded(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    memo(&page.facts().excluded[n.idx()], || {
        compute_excluded(page, n)
    })
    .copied()
}

fn compute_excluded(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    if page.style(n, Pseudo::None).display()? == Display::None {
        return Ok(true);
    }
    let snap = page.snapshot();
    let Some(p) = snap.parent(n) else {
        return Ok(false);
    };
    if excluded(page, p)?
        || page.style(p, Pseudo::None).content_visibility()? == ContentVisibility::Hidden
        || (snap.is_html(p, "dialog") && snap.attr(p, "open").is_none())
    {
        return Ok(true);
    }
    if snap.is_html(p, "details") && snap.attr(p, "open").is_none() {
        let first_summary = snap.children(p).find(|&c| snap.is_html(c, "summary"));
        return Ok(first_summary != Some(n));
    }
    Ok(false)
}

/// Not visible on screen (the negation of [`is_visible_on_screen`]).
pub fn is_hidden_visually(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(!is_visible_on_screen(page, n)?)
}

/// True when the element is painted somewhere a sighted user can scroll to (section 3).
/// `aria-hidden` and `inert` do not matter here. An `<area>` follows its image (or map), and an
/// `<option>` its `<select>` (a closed select gives its options no box; the observed matrix
/// counts them as on screen).
pub fn is_visible_on_screen(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    memo(&page.facts().on_screen[n.idx()], || {
        compute_on_screen(page, n)
    })
    .copied()
}

/// How far a user can scroll back towards the start to reach `n`: the window's scroll offsets
/// plus those of every scrolling (`overflow: auto|scroll`) ancestor. A box above or left of
/// the page origin is off screen only when no such scrolling brings it back.
pub fn scroll_reach(page: &Page<'_>, n: NodeId) -> Result<(f64, f64), HostError> {
    let vp = page.viewport()?;
    let snap = page.snapshot();
    let (mut sx, mut sy) = (vp.scroll_x, vp.scroll_y);
    for a in snap.ancestors(n).filter(|&a| snap.is_element(a)) {
        let s = page.style(a, Pseudo::None);
        let scrolls = |o: Overflow| matches!(o, Overflow::Auto | Overflow::Scroll);
        if scrolls(s.overflow_x()?) || scrolls(s.overflow_y()?) {
            let b = page.scroll(a)?;
            (sx, sy) = (sx + b.scroll_left, sy + b.scroll_top);
        }
    }
    Ok((sx, sy))
}

/// True when `r` (a box of `n` or of its text) lies wholly above or left of the page origin
/// and no scrolling brings it back. Scrolling ancestors are asked only for such boxes.
pub fn before_origin(page: &Page<'_>, n: NodeId, r: Rect) -> Result<bool, HostError> {
    let vp = page.viewport()?;
    if r.right() + vp.scroll_x > 0.0 && r.bottom() + vp.scroll_y > 0.0 {
        return Ok(false);
    }
    let (sx, sy) = scroll_reach(page, n)?;
    Ok(r.right() + sx <= 0.0 || r.bottom() + sy <= 0.0)
}

fn select_of_option(page: &Page<'_>, n: NodeId) -> Option<NodeId> {
    let snap = page.snapshot();
    if !snap.is_html(n, "option") {
        return None;
    }
    snap.ancestors(n).find(|&a| snap.is_html(a, "select"))
}

/// False for an element with no computed style or with `display: contents`: it has no box of
/// its own (Chrome reports 0x0 at the origin), so only its ancestors can put it off screen.
pub fn has_own_box(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let d = page.style(n, Pseudo::None).display()?;
    Ok(!matches!(d, Display::Uncomputed | Display::Contents))
}

fn compute_on_screen(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    if let Some(proxy) = area_proxy(page, n).or_else(|| select_of_option(page, n)) {
        return is_visible_on_screen(page, proxy);
    }
    if is_hidden_for_everyone(page, n)? {
        return Ok(false);
    }
    let snap = page.snapshot();
    let own = page.border_box(n)?;
    if has_own_box(page, n)? && before_origin(page, n, own)? {
        return Ok(false);
    }
    for a in core::iter::once(n).chain(snap.ancestors(n)) {
        let s = page.style(a, Pseudo::None);
        if s.opacity()? == 0.0 || clipped_to_nothing(s)? {
            return Ok(false);
        }
        if cuts_off(s, page.border_box(a)?, own)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `clip` on an absolutely positioned box, or `clip-path: inset()`, that leaves no area.
fn clipped_to_nothing(s: Style<'_, '_>) -> Result<bool, HostError> {
    let positioned = matches!(s.position()?, Position::Absolute | Position::Fixed);
    Ok((positioned && clip_rect_is_empty(s.clip()?)) || inset_is_empty(s.clip_path()?))
}

/// `rect(top, right, bottom, left)` whose width or height is at most 1px.
fn clip_rect_is_empty(clip: &str) -> bool {
    let Some(body) = clip
        .trim()
        .strip_prefix("rect(")
        .and_then(|r| r.strip_suffix(')'))
    else {
        return false;
    };
    let mut v = [0f64; 4];
    let mut parts = body.split([',', ' ']).filter(|p| !p.is_empty());
    for slot in &mut v {
        match parts
            .next()
            .map(|p| p.trim_end_matches("px").parse::<f64>())
        {
            Some(Ok(x)) => *slot = x,
            _ => return false,
        }
    }
    v[1] - v[3] <= 1.0 || v[2] - v[0] <= 1.0
}

/// `inset(<p>%)` with p >= 50 removes the whole box.
fn inset_is_empty(clip_path: &str) -> bool {
    let Some(body) = clip_path
        .trim()
        .strip_prefix("inset(")
        .and_then(|r| r.strip_suffix(')'))
    else {
        return false;
    };
    let first = body.split_whitespace().next().unwrap_or("");
    first
        .strip_suffix('%')
        .and_then(|p| p.parse::<f64>().ok())
        .is_some_and(|p| p >= 50.0)
}

/// Whether an `overflow` value hides what lies outside the box. Only `hidden` does:
/// `overflow: clip` hides nothing, even on a zero-size box (probed: blink/x-overflow-clip,
/// avoid-inline-spacing and color-contrast/x-overflow-clip-not-hiding).
pub fn hides_overflow(o: Overflow) -> bool {
    o == Overflow::Hidden
}

/// Below this border-box width or height, a box with `overflow: hidden` on both axes hides its
/// content (observed: 1.99px hides, 2px does not; `clip`, or `hidden` on one axis only, does not).
const MIN_HIDDEN_OVERFLOW_EXTENT: f64 = 2.0;

/// A box styled `s` with border box `b` hides all its content however the content overlaps it:
/// `overflow: hidden` on both axes and narrower or shorter than [`MIN_HIDDEN_OVERFLOW_EXTENT`]
/// (the visually-hidden pattern; an sr-only box of padding alone is 1.75px by 3.5px). The same
/// fact for on-screen visibility and for painted text (color-contrast).
pub fn hides_as_tiny_box(s: Style<'_, '_>, b: Rect) -> Result<bool, HostError> {
    Ok(hides_overflow(s.overflow_x()?)
        && hides_overflow(s.overflow_y()?)
        && b.width.min(b.height) < MIN_HIDDEN_OVERFLOW_EXTENT)
}

/// An ancestor (or the element itself) with `overflow: hidden` on an axis hides the element
/// when the element lies wholly outside it on that axis, or when the element's own box has no
/// area (observed: blink/x-zero-area-in-hidden; an empty `<marquee>`). `overflow: clip` does not
/// hide here (observed: blink/x-overflow-clip). A tiny box hidden on both axes hides whatever
/// it holds ([`hides_as_tiny_box`]; blink/x-clip-tiny, color-contrast/x-clip-tiny-*).
fn cuts_off(s: Style<'_, '_>, a: Rect, own: Rect) -> Result<bool, HostError> {
    let no_area = own.width <= 0.0 || own.height <= 0.0;
    let outside =
        |lo: f64, size: f64, alo: f64, asize: f64| no_area || lo > alo + asize || lo + size < alo;
    Ok(hides_as_tiny_box(s, a)?
        || (hides_overflow(s.overflow_x()?) && outside(own.x, own.width, a.x, a.width))
        || (hides_overflow(s.overflow_y()?) && outside(own.y, own.height, a.y, a.height)))
}
