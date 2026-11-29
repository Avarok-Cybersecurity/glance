//! `target`, `ancestry` and `xpath` over the arena (docs/spec/results-selectors.md).
//! Only top-window levels exist in this slice; frame levels are prefixed by the API layer.

mod escape;
mod lookup;
mod matcher;
mod paths;
mod target;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

pub use lookup::{PathFlags, paths_json};
pub use matcher::{AttrOp, Complex, Compound};
use target::RootIndex;

use crate::engine::RunOptions;
use crate::engine::meta::Impact;
use crate::results::{CheckOut, NodeOut, NodeResult, RelatedOut, SelectorPath};
use crate::snapshot::{NodeId, Snapshot};

/// Selector generation for one run, with per-root indexes built on first use.
pub struct Paths<'a> {
    snap: &'a Snapshot,
    selectors: bool,
    ancestry: bool,
    xpath: bool,
    absolute: bool,
    roots: RefCell<BTreeMap<u32, RootIndex>>,
}

impl<'a> Paths<'a> {
    pub fn new(snap: &'a Snapshot, o: &RunOptions) -> Self {
        Self::from_flags(
            snap,
            &PathFlags {
                selectors: o.selectors,
                ancestry: o.ancestry,
                xpath: o.xpath,
                absolute_paths: o.absolute_paths,
            },
        )
    }

    pub fn from_flags(snap: &'a Snapshot, f: &PathFlags) -> Self {
        Self {
            snap,
            selectors: f.selectors,
            ancestry: f.ancestry,
            xpath: f.xpath,
            absolute: f.absolute_paths,
            roots: RefCell::new(BTreeMap::new()),
        }
    }

    fn with_root<T>(&self, root: u32, f: impl FnOnce(&RootIndex) -> T) -> T {
        let mut roots = self.roots.borrow_mut();
        let ix = roots
            .entry(root)
            .or_insert_with(|| RootIndex::build(self.snap, root));
        f(ix)
    }

    /// The node and its shadow hosts, outermost host first.
    fn chain(&self, n: NodeId) -> Vec<NodeId> {
        let mut chain = alloc::vec![n];
        let mut cur = n;
        while let Some(h) = self.snap.root_host(self.snap.root(cur)) {
            chain.push(h);
            cur = h;
        }
        chain.reverse();
        chain
    }

    fn levels(&self, n: NodeId, step: impl Fn(&Self, NodeId) -> String) -> Vec<SelectorPath> {
        let chain = self.chain(n);
        let parts: Vec<String> = chain.iter().map(|&e| step(self, e)).collect();
        let level = if parts.len() == 1 {
            SelectorPath::Plain(parts.into_iter().next().unwrap_or_default())
        } else {
            SelectorPath::Shadow(parts)
        };
        alloc::vec![level]
    }

    pub fn target(&self, n: NodeId) -> Vec<SelectorPath> {
        self.levels(n, |p, e| {
            let sel = p.with_root(p.snap.root(e), |ix| target::selector(p.snap, ix, e));
            if p.absolute {
                paths::absolute(p.snap, e, &sel, |id| p.id_unique(e, id))
            } else {
                sel
            }
        })
    }

    pub fn ancestry(&self, n: NodeId) -> Vec<SelectorPath> {
        self.levels(n, |p, e| paths::ancestry(p.snap, e))
    }

    pub fn xpath(&self, n: NodeId) -> Vec<String> {
        alloc::vec![paths::xpath(self.snap, n, |e, id| self.id_unique(e, id))]
    }

    fn id_unique(&self, e: NodeId, id: &str) -> bool {
        self.with_root(self.snap.root(e), |ix| ix.id_is_unique(id))
    }

    pub fn node(
        &self,
        n: NodeId,
        result: NodeResult,
        impact: Option<Impact>,
        lists: [Vec<CheckOut>; 3],
    ) -> NodeOut {
        let [any, all, none] = lists;
        NodeOut {
            node: n.0,
            result,
            impact,
            any,
            all,
            none,
            target: self.selectors.then(|| self.target(n)),
            ancestry: self.ancestry.then(|| self.ancestry(n)),
            xpath: self.xpath.then(|| self.xpath(n)),
        }
    }

    pub fn related(&self, n: NodeId) -> RelatedOut {
        RelatedOut {
            node: n.0,
            target: self.selectors.then(|| self.target(n)),
            ancestry: self.ancestry.then(|| self.ancestry(n)),
            xpath: self.xpath.then(|| self.xpath(n)),
        }
    }
}
