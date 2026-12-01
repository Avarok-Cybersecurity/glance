//! scrollable-region-focusable: a region that scrolls can be scrolled from the keyboard
//! (WCAG 2.1.1, 2.1.3). Applies to elements whose `overflow-x` or `overflow-y` is `auto` or
//! `scroll`, whose scroll size exceeds the client size by more than 13px on such an axis, and
//! that hold text or content (see [`is_content`]) not wholly inside their box at the initial position, or
//! an element beside text that is not (even an empty one). Native controls
//! (`textarea`, `select`), the document scroller (`html`, `body`) and a `listbox` a combobox
//! controls are not tested. any: `focusable-content` (a descendant in the tab order; cannot
//! tell when the only focusable descendants have a negative tabindex, which are related),
//! `focusable-element` (the scroller is in the tab order or is editable). Data null.

use alloc::vec::Vec;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::focus::{is_focusable, is_tabbable};
use crate::facts::roles::{explicit_role, role};
use crate::facts::text_boxes::descendants;
use crate::facts::visibility::{has_own_box, is_hidden_for_everyone};
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::{Display, Overflow};

const NATIVE: [&str; 4] = ["html", "body", "textarea", "select"];
/// Elements that are content to scroll to without text (observed, #srf-content-kinds): these
/// tags when they carry no explicit role, and elements whose role is one of [`CONTENT_ROLES`]
/// (an explicit role decides alone: `<img role="presentation">` is not content, `<embed>` and
/// `role="button"` are not).
const CONTENT_TAGS: [&str; 12] = [
    "img", "svg", "math", "canvas", "video", "audio", "iframe", "object", "input", "select",
    "textarea", "button",
];
const CONTENT_ROLES: [&str; 9] = [
    "img",
    "checkbox",
    "slider",
    "progressbar",
    "meter",
    "spinbutton",
    "radio",
    "scrollbar",
    "textbox",
];

/// `d` is content to scroll to: of a content kind, however hidden (`visibility: hidden`, or
/// `display: none` with its 0x0 box at the page origin, outside the scroller: observed).
fn is_content(page: &Page<'_>, d: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    let input_hidden = snap.is_html(d, "input")
        && snap
            .attr(d, "type")
            .is_some_and(|t| t.eq_ignore_ascii_case("hidden"));
    if !snap.is_element(d) || input_hidden {
        return Ok(false);
    }
    Ok(match explicit_role(page, d) {
        Some(r) => CONTENT_ROLES.contains(&r),
        // `svg` and `math` are not HTML elements: the tag alone decides.
        None => {
            CONTENT_TAGS.iter().any(|t| snap.tag(d) == *t)
                || role(page, d)?.is_some_and(|r| CONTENT_ROLES.contains(&r))
        }
    })
}

fn scrolls(o: Overflow) -> bool {
    matches!(o, Overflow::Auto | Overflow::Scroll)
}

/// The rect lies wholly inside `outer`.
fn in_view(outer: &Rect, r: &Rect) -> bool {
    r.x >= outer.x && r.y >= outer.y && r.right() <= outer.right() && r.bottom() <= outer.bottom()
}

/// Overflow up to this many px on an axis does not make a region scrollable (observed: 13px
/// of overflow is not tested, 14px is, whatever the font size).
const MIN_OVERFLOW: f64 = 13.0;

/// A `listbox` named by the `aria-controls` or `aria-owns` of an element whose role is combobox.
fn controlled_listbox(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    let Some(id) = snap.attr(n, "id").filter(|id| !id.is_empty()) else {
        return Ok(false);
    };
    if role(page, n)? != Some("listbox") {
        return Ok(false);
    }
    for c in snap.nodes() {
        let names = |a: &str| {
            snap.attr(c, a)
                .is_some_and(|v| v.split_ascii_whitespace().any(|t| t == id))
        };
        if (names("aria-controls") || names("aria-owns")) && role(page, c)? == Some("combobox") {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Some text run (rendered or `visibility: hidden`) or embedded content of `n` is not wholly
/// inside `n`'s border box, or an element beside a text run (a child of the element holding
/// it, `n` included) is not, even an empty one (observed: srf-empty-filler).
fn hides_content(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let own = page.border_box(n)?;
    let snap = page.snapshot();
    for d in core::iter::once(n).chain(descendants(page, n)) {
        if !snap.is_element(d) && !snap.text(d).trim().is_empty() {
            if page.text_rects(d)?.iter().any(|r| !in_view(&own, r)) {
                return Ok(true);
            }
            continue;
        }
        if snap.is_element(d) && sibling_leaves(page, d, &own)? {
            return Ok(true);
        }
        if d == n {
            continue;
        }
        if is_content(page, d)? && !in_view(&own, &page.border_box(d)?) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `e` holds a text run of its own and an element child with a box of its own (not
/// `display: none` or `contents`, observed) not wholly inside `own`.
fn sibling_leaves(page: &Page<'_>, e: NodeId, own: &Rect) -> Result<bool, HostError> {
    let snap = page.snapshot();
    let has_text = |c: NodeId| !snap.is_element(c) && !snap.text(c).trim().is_empty();
    if !snap.children(e).any(has_text) {
        return Ok(false);
    }
    for c in snap.children(e).filter(|&c| snap.is_element(c)) {
        let boxed =
            has_own_box(page, c)? && page.style(c, Pseudo::None).display()? != Display::None;
        if boxed && !in_view(own, &page.border_box(c)?) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    if !snap.is_element(n) || NATIVE.iter().any(|t| snap.is_html(n, t)) {
        return Ok(false);
    }
    // A media element's children (`track`, `source`) are never rendered and have no
    // computed style to read.
    if snap
        .ancestors(n)
        .any(|a| snap.is_html(a, "audio") || snap.is_html(a, "video"))
    {
        return Ok(false);
    }
    let s = page.style(n, Pseudo::None);
    let (x, y) = (scrolls(s.overflow_x()?), scrolls(s.overflow_y()?));
    if !(x || y) || is_hidden_for_everyone(page, n)? || is_hidden_for_at(page, n)? {
        return Ok(false);
    }
    let b = page.scroll(n)?;
    let overflows = (x && b.scroll_width - b.client_width > MIN_OVERFLOW)
        || (y && b.scroll_height - b.client_height > MIN_OVERFLOW);
    if !overflows || controlled_listbox(page, n)? {
        return Ok(false);
    }
    Ok(hides_content(page, n)?)
}

fn focusable_content(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let mut untabbable: Vec<NodeId> = Vec::new();
    for d in descendants(page, n) {
        if is_tabbable(page, d)? {
            return Ok(CheckOutcome::bare(Tri::True));
        }
        if is_focusable(page, d)? {
            untabbable.push(d);
        }
    }
    if untabbable.is_empty() {
        return Ok(CheckOutcome::bare(Tri::False));
    }
    Ok(CheckOutcome {
        result: Tri::Undefined,
        data: serde_json::Value::Null,
        related: untabbable,
    })
}

fn focusable_element(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let editable = page.snapshot().tables().nodes.content_editable[n.idx()] == 1;
    Ok(CheckOutcome::bare(if editable || is_tabbable(page, n)? {
        Tri::True
    } else {
        Tri::False
    }))
}

pub const RULE: Rule = Rule {
    id: "scrollable-region-focusable",
    applies,
    checks: &[
        Check {
            id: "focusable-content",
            evaluate: focusable_content,
        },
        Check {
            id: "focusable-element",
            evaluate: focusable_element,
        },
    ],
    after: None,
};
