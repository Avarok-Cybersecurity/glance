//! Pointer targets (docs/spec/rules-visual-target-size-1.md): the focusable widgets of the page
//! with their border boxes, indexed once per run in a grid, so that neighbour and overlap
//! questions are answered from stored rects. Painting order, needed only where two targets
//! overlap or something may cover a target, comes from hit tests (facts::target_paint).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cell::{OnceCell, RefCell};

use super::cache::memo;
use super::focus::{is_focusable, is_tabbable};
use super::roles::get_role_type;
use super::target_paint::Uncovered;
use super::text_boxes::rendered_text_nodes;
use super::visibility::is_hidden_for_everyone;
use crate::aria::RoleType;
use crate::geometry::Grid;
use crate::host::{HostError, Pseudo, Rect};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::Display;

/// Side of a grid cell in CSS px; about twice the default 24px target spacing.
const CELL: f64 = 64.0;

/// One target: an element a pointer can activate.
pub struct Target {
    pub node: NodeId,
    pub rect: Rect,
    pub tabbable: bool,
    /// Inline in text (the exception): not tested itself, but still a neighbour and a cover.
    pub in_text: bool,
}

pub struct TargetIndex {
    pub items: Vec<Target>,
    pub(crate) grid: Grid,
    by_node: BTreeMap<NodeId, u32>,
    pub(crate) uncovered: Vec<OnceCell<Uncovered>>,
    /// `(below, above)` item pairs already ordered by a hit test.
    pub(crate) order: RefCell<BTreeMap<(u32, u32), bool>>,
}

impl TargetIndex {
    pub fn item(&self, n: NodeId) -> Option<u32> {
        self.by_node.get(&n).copied()
    }
}

/// The element's role is a widget, composite or link role.
pub(crate) fn is_widget(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(matches!(
        get_role_type(page, n)?,
        Some(RoleType::Widget | RoleType::Composite | RoleType::Link)
    ))
}

/// Inline-level display (inline, inline-block, inline-flex, ...).
pub(crate) fn inline_level(d: Display) -> bool {
    matches!(
        d,
        Display::Inline
            | Display::InlineBlock
            | Display::InlineFlex
            | Display::InlineGrid
            | Display::InlineTable
    )
}

/// A focusable, rendered widget (not an image-map area), before the inline exception.
fn is_candidate(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    Ok(snap.is_element(n)
        && !snap.is_html(n, "area")
        && is_focusable(page, n)?
        && !is_hidden_for_everyone(page, n)?
        && is_widget(page, n)?)
}

/// The nearest flattened ancestor of `n` that is not inline-level (nor `display: contents`).
fn block_container(page: &Page<'_>, n: NodeId) -> Result<Option<NodeId>, HostError> {
    for a in page.snapshot().ancestors(n) {
        let d = page.style(a, Pseudo::None)?.display;
        if !inline_level(d) && d != Display::Contents {
            return Ok(Some(a));
        }
    }
    Ok(None)
}

/// Elements whose text is part of a form control, never prose around a target.
const CONTROL_TEXT: [&str; 4] = ["select", "option", "optgroup", "textarea"];

/// `block` holds rendered text in its own inline content (not inside a block-level
/// descendant) that no candidate (nor form control) holds.
fn has_free_text(
    page: &Page<'_>,
    block: NodeId,
    candidates: &BTreeMap<NodeId, u32>,
) -> Result<bool, HostError> {
    let snap = page.snapshot();
    for t in rendered_text_nodes(page, block)? {
        let held = snap.ancestors(t).take_while(|&a| a != block).any(|a| {
            candidates.contains_key(&a) || CONTROL_TEXT.iter().any(|t| snap.is_html(a, t))
        });
        if !held && block_container(page, t)? == Some(block) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Builds the index. The inline exception marks `in_text` an inline-level candidate whose
/// nearest block container holds rendered text outside every candidate (a link in a sentence,
/// a checkbox in a label with text); a link alone in a list item is not. Marked targets are
/// not tested but still count as neighbours (observed).
fn build(page: &Page<'_>) -> Result<TargetIndex, HostError> {
    let snap = page.snapshot();
    let mut candidates = BTreeMap::new();
    for n in snap.nodes() {
        if is_candidate(page, n)? {
            candidates.insert(n, 0);
        }
    }
    let mut free_text: BTreeMap<NodeId, bool> = BTreeMap::new();
    let mut items = Vec::new();
    for &n in candidates.keys() {
        let mut in_text = false;
        if inline_level(page.style(n, Pseudo::None)?.display)
            && let Some(block) = block_container(page, n)?
        {
            in_text = match free_text.get(&block) {
                Some(v) => *v,
                None => {
                    let v = has_free_text(page, block, &candidates)?;
                    free_text.insert(block, v);
                    v
                }
            };
        }
        items.push(Target {
            node: n,
            in_text,
            rect: page.border_box(n)?,
            tabbable: is_tabbable(page, n)?,
        });
    }
    let rects: Vec<Rect> = items.iter().map(|t| t.rect).collect();
    let by_node = items
        .iter()
        .enumerate()
        .map(|(i, t)| (t.node, i as u32))
        .collect();
    Ok(TargetIndex {
        grid: Grid::new(&rects, CELL),
        uncovered: (0..items.len()).map(|_| OnceCell::new()).collect(),
        items,
        by_node,
        order: RefCell::new(BTreeMap::new()),
    })
}

/// The page's targets, built on first use.
pub fn targets<'p>(page: &'p Page<'_>) -> Result<&'p TargetIndex, HostError> {
    memo(&page.facts().targets, || build(page))
}

/// One of `a`, `b` is a flattened-tree ancestor of the other.
pub fn related_in_tree(page: &Page<'_>, a: NodeId, b: NodeId) -> bool {
    let snap = page.snapshot();
    snap.ancestors(a).any(|x| x == b) || snap.ancestors(b).any(|x| x == a)
}
