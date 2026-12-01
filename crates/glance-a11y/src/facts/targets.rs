//! Pointer targets (docs/spec/rules-visual-target-size-1.md): the focusable widgets of the page
//! with their border boxes, indexed once per run in a grid, so that neighbour and overlap
//! questions are answered from stored rects. Painting order, needed only where two targets
//! overlap or something may cover a target, comes from hit tests (facts::target_paint).

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cell::{OnceCell, RefCell};
use core::iter;

use super::cache::memo;
use super::focus::{is_focusable, is_tabbable};
use super::roles::{get_role_type, role};
use super::target_inline::InlineException;
use super::target_paint::Uncovered;
use super::target_pairs::destination;
use super::visibility::is_hidden_for_everyone;
use crate::aria::RoleType;
use crate::generated::snapshot_columns::NS_SVG;
use crate::geometry::Grid;
use crate::host::{HostError, Rect};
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
    /// Where a link goes (facts::target_pairs::destination); `None` for other targets.
    pub dest: Option<Box<str>>,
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

/// A role a target can have (observed): widget and link roles but `tabpanel`, and of the
/// composite roles only `listbox` and `combobox` (a tablist, grid, menu, radiogroup or tree is
/// not one target; its items are).
fn is_target_role(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(match role(page, n)? {
        Some("tabpanel") => false,
        Some("listbox" | "combobox") => true,
        _ => matches!(
            get_role_type(page, n)?,
            Some(RoleType::Widget | RoleType::Link)
        ),
    })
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

/// A focusable, rendered widget (not an image-map area, nothing in an `<svg>`, even in its
/// `foreignObject` (observed)), before the inline exception.
fn is_candidate(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    let in_svg = || {
        iter::once(n)
            .chain(snap.ancestors(n))
            .any(|a| snap.namespace(a) == NS_SVG)
    };
    Ok(snap.is_element(n)
        && !snap.is_html(n, "area")
        && !in_svg()
        && is_focusable(page, n)?
        && !is_hidden_for_everyone(page, n)?
        && is_target_role(page, n)?)
}

/// Builds the index, marking `in_text` the candidates under the inline exception
/// (facts::target_inline). Marked targets are not tested but still count as neighbours
/// (observed).
fn build(page: &Page<'_>) -> Result<TargetIndex, HostError> {
    let snap = page.snapshot();
    let mut candidates = BTreeMap::new();
    for n in snap.nodes() {
        if is_candidate(page, n)? {
            candidates.insert(n, 0);
        }
    }
    let mut exception = InlineException::default();
    let mut items = Vec::new();
    for &n in candidates.keys() {
        items.push(Target {
            node: n,
            in_text: exception.in_text(page, n, &candidates)?,
            rect: page.border_box(n)?,
            tabbable: is_tabbable(page, n)?,
            dest: destination(page, n)?,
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
