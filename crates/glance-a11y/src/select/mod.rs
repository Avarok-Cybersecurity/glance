//! `target`, `ancestry` and `xpath` over the arena (docs/spec/results-selectors.md; the
//! heuristic, inferred black-box, in docs/design/10-selectors.md). Only top-window levels
//! exist here; frame levels are prefixed by the API layer.

mod escape;
mod feature;
mod index;
mod lookup;
mod matcher;
mod paths;
mod step;
mod target;
mod url;

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{OnceCell, RefCell};

use index::Index;
pub use lookup::{PathFlags, paths_json};
pub use matcher::{AttrOp, Complex, Compound};

use crate::engine::RunOptions;
use crate::engine::meta::Impact;
use crate::results::{CheckOut, NodeOut, NodeResult, RelatedOut, SelectorPath};
use crate::snapshot::{NodeId, Snapshot};

/// Selector generation for one run: the index is built on first use, each element's positioned
/// step once, since every descendant's target may reuse it, and each element's target once,
/// since many rules list the same element; chains' candidate lists are shared (target.rs).
pub struct Paths<'a> {
    snap: &'a Snapshot,
    selectors: bool,
    ancestry: bool,
    xpath: bool,
    absolute: bool,
    index: OnceCell<Index<'a>>,
    steps: RefCell<BTreeMap<u32, Rc<step::Step>>>,
    step_ids: RefCell<BTreeMap<String, u32>>,
    targets: RefCell<BTreeMap<u32, Vec<SelectorPath>>>,
    chains: target::Chains,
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
            index: OnceCell::new(),
            steps: RefCell::new(BTreeMap::new()),
            step_ids: RefCell::new(BTreeMap::new()),
            targets: RefCell::new(BTreeMap::new()),
            chains: target::Chains::default(),
        }
    }

    fn index(&self) -> &Index<'a> {
        self.index.get_or_init(|| Index::build(self.snap))
    }

    fn positioned(&self, n: NodeId) -> Rc<step::Step> {
        if let Some(s) = self.steps.borrow().get(&n.0) {
            return Rc::clone(s);
        }
        let c = step::positioned(self.snap, self.index(), n);
        let css = matcher::chain_css(core::slice::from_ref(&c));
        let id = {
            let mut ids = self.step_ids.borrow_mut();
            let next = ids.len() as u32;
            *ids.entry(css.clone()).or_insert(next)
        };
        let s = Rc::new(step::Step { c, css, id });
        self.steps.borrow_mut().insert(n.0, Rc::clone(&s));
        s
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
        if let Some(t) = self.targets.borrow().get(&n.0) {
            return t.clone();
        }
        let t = self.target_uncached(n);
        self.targets.borrow_mut().insert(n.0, t.clone());
        t
    }

    fn target_uncached(&self, n: NodeId) -> Vec<SelectorPath> {
        self.levels(n, |p, e| {
            let positioned = |x| p.positioned(x);
            if p.absolute {
                target::absolute(p.snap, p.index(), &p.chains, e, positioned)
            } else {
                target::selector(p.snap, p.index(), &p.chains, e, positioned)
            }
        })
    }

    pub fn ancestry(&self, n: NodeId) -> Vec<SelectorPath> {
        self.levels(n, |p, e| paths::ancestry(p.snap, e))
    }

    /// An id step is used when exactly one element of the document (not of the element's own
    /// root) carries the id: observed `//b[@id='x']` for a shadow `b#x` beside a light `p#x`,
    /// and `/ul` for a shadow `ul#q` whose id the document lacks.
    pub fn xpath(&self, n: NodeId) -> Vec<String> {
        let ix = self.index();
        alloc::vec![paths::xpath(self.snap, n, |id| ix.id_is_unique(0, id))]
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
