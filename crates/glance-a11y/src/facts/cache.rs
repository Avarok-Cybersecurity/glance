//! Per-run memo slots for the facts. A slot is filled only by a successful computation, so a
//! host error is reported again (not hidden) when the fact is asked for a second time.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::OnceCell;

use super::boxes::BoxIndex;
use crate::host::HostError;
use crate::snapshot::NodeId;

pub(crate) type Slots<T> = Vec<OnceCell<T>>;

fn slots<T>(n: usize) -> Slots<T> {
    (0..n).map(|_| OnceCell::new()).collect()
}

/// Elements by id, per DOM root: `(root row, id)` to the first element in tree order.
pub(crate) type IdIndex<'a> = BTreeMap<(u32, &'a str), NodeId>;

/// `<label for>` elements, per DOM root: `(root row, for value)` to the labels in tree order.
pub(crate) type LabelIndex<'a> = BTreeMap<(u32, &'a str), Vec<NodeId>>;

pub struct FactCache<'a> {
    pub(crate) excluded: Slots<bool>,
    pub(crate) on_screen: Slots<bool>,
    pub(crate) hidden_for_at: Slots<bool>,
    pub(crate) focusable: Slots<bool>,
    pub(crate) role: Slots<Option<&'static str>>,
    pub(crate) name: Slots<String>,
    pub(crate) ids: OnceCell<IdIndex<'a>>,
    pub(crate) label_for: OnceCell<LabelIndex<'a>>,
    pub(crate) targets: OnceCell<super::targets::TargetIndex>,
    /// Per block container: link-in-text-block's text runs (rules/layout/link_in_text_block).
    pub(crate) block_text: Slots<crate::rules::layout::link_in_text_block::runs::Runs>,
    /// Visible positioned elements with their border boxes, in tree order.
    pub(crate) positioned: OnceCell<Vec<(NodeId, crate::host::Rect)>>,
    pub(crate) boxes: OnceCell<BoxIndex>,
    /// Elements a disabled widget names through `aria-labelledby` (color-contrast).
    pub(crate) disabled_labels: OnceCell<alloc::collections::BTreeSet<NodeId>>,
    pub(crate) id_groups: OnceCell<super::id_refs::IdGroups<'a>>,
    pub(crate) referenced_ids: OnceCell<super::id_refs::RefSet<'a>>,
    pub(crate) modals: OnceCell<Vec<NodeId>>,
    pub(crate) owners: OnceCell<BTreeMap<NodeId, NodeId>>,
}

impl FactCache<'_> {
    pub(crate) fn new(n: usize) -> Self {
        Self {
            excluded: slots(n),
            on_screen: slots(n),
            hidden_for_at: slots(n),
            focusable: slots(n),
            role: slots(n),
            name: slots(n),
            ids: OnceCell::new(),
            label_for: OnceCell::new(),
            targets: OnceCell::new(),
            block_text: slots(n),
            positioned: OnceCell::new(),
            boxes: OnceCell::new(),
            disabled_labels: OnceCell::new(),
            id_groups: OnceCell::new(),
            referenced_ids: OnceCell::new(),
            modals: OnceCell::new(),
            owners: OnceCell::new(),
        }
    }
}

/// Returns the memoised fact, or computes it once and stores a successful answer.
pub(crate) fn memo<T>(
    cell: &OnceCell<T>,
    compute: impl FnOnce() -> Result<T, HostError>,
) -> Result<&T, HostError> {
    if let Some(v) = cell.get() {
        return Ok(v);
    }
    let v = compute()?;
    Ok(cell.get_or_init(|| v))
}
