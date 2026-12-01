//! Computed style, read from the host one group at a time (schema/styles.json groups): a group
//! is read when a rule or fact first asks for it on that element, and kept for the run. Most
//! elements are only asked for a group or two, so most properties are never read.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::OnceCell;

use crate::facts::cache::memo;
use crate::host::{HostError, Pseudo};
use crate::page::Page;
use crate::snapshot::NodeId;
use crate::style::{GroupStyle, StyleGroup};

type Groups = [OnceCell<GroupStyle>; StyleGroup::ALL.len()];

/// Per element and pseudo-element, the groups read so far.
pub(crate) struct StyleCache {
    rows: [Vec<OnceCell<Box<Groups>>>; 3],
}

impl StyleCache {
    pub(crate) fn new(n: usize) -> Self {
        let slots = || (0..n).map(|_| OnceCell::new()).collect();
        Self {
            rows: [slots(), slots(), slots()],
        }
    }

    /// `group` of `n` (or its pseudo-element), read with `read` the first time.
    pub(crate) fn get(
        &self,
        n: NodeId,
        pseudo: Pseudo,
        group: StyleGroup,
        read: impl FnOnce() -> Result<GroupStyle, HostError>,
    ) -> Result<&GroupStyle, HostError> {
        let groups = self.rows[pseudo.code() as usize][n.idx()]
            .get_or_init(|| Box::new(core::array::from_fn(|_| OnceCell::new())));
        memo(&groups[group.code() as usize], read)
    }
}

/// The computed style of one element or pseudo-element. Its per-property getters (generated in
/// style_groups/access.rs) read the property's group from the host on first use.
#[derive(Clone, Copy)]
pub struct Style<'p, 'a> {
    page: &'p Page<'a>,
    node: NodeId,
    pseudo: Pseudo,
}

impl<'p, 'a> Style<'p, 'a> {
    pub(crate) fn new(page: &'p Page<'a>, node: NodeId, pseudo: Pseudo) -> Self {
        Self { page, node, pseudo }
    }

    pub(crate) fn group(&self, group: StyleGroup) -> Result<&'p GroupStyle, HostError> {
        self.page.style_group(self.node, self.pseudo, group)
    }
}
