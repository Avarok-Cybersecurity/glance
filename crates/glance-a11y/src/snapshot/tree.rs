//! Per-node accessors over the arena.

use super::{NodeId, Snapshot, opt};
use crate::generated::snapshot_columns::{KIND_ELEMENT, NONE, NS_HTML};

/// The native check state of a checkbox or radio (`indeterminate` wins over `checked`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    False,
    True,
    Mixed,
}

impl CheckState {
    /// The ARIA token for this state.
    pub fn as_str(self) -> &'static str {
        match self {
            CheckState::False => "false",
            CheckState::True => "true",
            CheckState::Mixed => "mixed",
        }
    }
}

/// Children of a node in flattened order.
pub struct Children<'a> {
    snap: &'a Snapshot,
    next: u32,
}

impl Iterator for Children<'_> {
    type Item = NodeId;
    fn next(&mut self) -> Option<NodeId> {
        let cur = opt(self.next)?;
        self.next = self.snap.next_sibling[cur.idx()];
        Some(cur)
    }
}

impl Snapshot {
    pub fn is_element(&self, n: NodeId) -> bool {
        self.tables.nodes.kind[n.idx()] == KIND_ELEMENT
    }

    /// Element local name (lower-case for HTML); `""` for text nodes.
    pub fn tag(&self, n: NodeId) -> &str {
        match self.tables.nodes.tag[n.idx()] {
            NONE => "",
            id => self.strings.get(id),
        }
    }

    pub fn namespace(&self, n: NodeId) -> u8 {
        self.tables.nodes.ns[n.idx()]
    }

    /// True for an HTML-namespace element with this local name.
    pub fn is_html(&self, n: NodeId, tag: &str) -> bool {
        self.is_element_in(n, NS_HTML, tag)
    }

    /// True for an element in namespace `ns` with this local name.
    pub fn is_element_in(&self, n: NodeId, ns: u8, tag: &str) -> bool {
        self.is_element(n)
            && self.namespace(n) == ns
            && self.strings.is(self.tables.nodes.tag[n.idx()], tag)
    }

    /// Text data; `""` for elements.
    pub fn text(&self, n: NodeId) -> &str {
        match self.tables.nodes.data[n.idx()] {
            NONE => "",
            id => self.strings.get(id),
        }
    }

    pub fn parent(&self, n: NodeId) -> Option<NodeId> {
        opt(self.tables.nodes.parent[n.idx()])
    }

    pub fn children(&self, n: NodeId) -> Children<'_> {
        Children {
            snap: self,
            next: self.first_child[n.idx()],
        }
    }

    /// Flattened-tree ancestors, nearest first.
    pub fn ancestors(&self, n: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        core::iter::successors(self.parent(n), move |&p| self.parent(p))
    }

    /// Attributes as (name, value), in source order.
    pub fn attrs(&self, n: NodeId) -> impl Iterator<Item = (&str, &str)> + '_ {
        let start = self.tables.nodes.attr_start[n.idx()] as usize;
        let end = start + self.tables.nodes.attr_count[n.idx()] as usize;
        (start..end).map(move |i| {
            (
                self.strings.get(self.tables.attrs.name[i]),
                self.strings.get(self.tables.attrs.value[i]),
            )
        })
    }

    /// Compares names only; the value is read for the matching attribute alone.
    pub fn attr(&self, n: NodeId, name: &str) -> Option<&str> {
        let start = self.tables.nodes.attr_start[n.idx()] as usize;
        let end = start + self.tables.nodes.attr_count[n.idx()] as usize;
        let a = &self.tables.attrs;
        (start..end)
            .find(|&i| self.strings.is(a.name[i], name))
            .map(|i| self.strings.get(a.value[i]))
    }

    /// What the element's exposed ElementInternals hold, as (name, value): `role` and ARIA
    /// attribute names (`aria-checked`), in collector order.
    pub fn internals(&self, n: NodeId) -> impl Iterator<Item = (&str, &str)> + '_ {
        let it = &self.tables.internals;
        let start = it.node.partition_point(|&r| r < n.0);
        let end = start + it.node[start..].partition_point(|&r| r == n.0);
        (start..end).map(move |i| (self.strings.get(it.name[i]), self.strings.get(it.value[i])))
    }

    /// One value the element's internals expose (`role`, `aria-expanded`, ...).
    pub fn internal(&self, n: NodeId, name: &str) -> Option<&str> {
        self.internals(n).find(|(k, _)| *k == name).map(|(_, v)| v)
    }

    /// An ARIA state or property as assistive technology gets it: the attribute, else the same
    /// property on the element's exposed internals (integration-fixtures.md §6(a)).
    pub fn aria_value(&self, n: NodeId, name: &str) -> Option<&str> {
        self.attr(n, name).or_else(|| self.internal(n, name))
    }

    /// The document has at least one open shadow root.
    pub fn has_shadow_roots(&self) -> bool {
        self.tables.roots.host.len() > 1
    }

    /// Row of the roots table holding the node (0 = the document).
    pub fn root(&self, n: NodeId) -> u32 {
        self.tables.nodes.root[n.idx()]
    }

    /// The shadow host of a root row; `None` for the document.
    pub fn root_host(&self, root: u32) -> Option<NodeId> {
        opt(self.tables.roots.host[root as usize])
    }

    /// DOM parent element (not the flattened parent), when it is in the snapshot.
    pub fn dom_parent(&self, n: NodeId) -> Option<NodeId> {
        opt(self.tables.nodes.dom_parent[n.idx()])
    }

    pub fn nth_child(&self, n: NodeId) -> u32 {
        self.tables.nodes.nth_child[n.idx()]
    }

    pub fn nth_of_type(&self, n: NodeId) -> u32 {
        self.tables.nodes.nth_of_type[n.idx()]
    }

    pub fn sibling_count(&self, n: NodeId) -> u32 {
        self.tables.nodes.siblings[n.idx()]
    }

    pub fn same_type_count(&self, n: NodeId) -> u32 {
        self.tables.nodes.same_type[n.idx()]
    }

    /// The DOM `value` of an HTML `input` or `textarea`; `None` for other nodes.
    pub fn value(&self, n: NodeId) -> Option<&str> {
        match self.tables.nodes.value[n.idx()] {
            NONE => None,
            id => Some(self.strings.get(id)),
        }
    }

    /// The selectedness of an HTML `option` (false for every other node).
    pub fn selected(&self, n: NodeId) -> bool {
        self.tables.nodes.selected[n.idx()] == 1
    }

    /// The check state of an HTML `input`: `Mixed` when `indeterminate`, else from `checked`.
    pub fn check_state(&self, n: NodeId) -> CheckState {
        match self.tables.nodes.checked[n.idx()] {
            2 => CheckState::Mixed,
            1 => CheckState::True,
            _ => CheckState::False,
        }
    }

    /// The element matches `:modal`: a dialog opened with `showModal`, or a fullscreen element.
    pub fn is_modal(&self, n: NodeId) -> bool {
        self.tables.nodes.modal[n.idx()] == 1
    }

    /// Bit 0 of the context flags: the node is in the run's context.
    pub fn in_context(&self, n: NodeId) -> bool {
        self.tables.nodes.ctx[n.idx()] & 1 == 1
    }
}
