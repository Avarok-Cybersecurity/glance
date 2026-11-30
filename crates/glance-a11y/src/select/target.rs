//! `target` within one root (docs/design/10-selectors.md, "Targets"): the element's step if
//! unique, then with its position, then with ancestor steps prefixed one at a time; `:root`
//! when even the full chain is not unique. The absolute form is the full chain of positioned
//! steps. Uniqueness narrows one candidate list level by level, so no step rescans the root;
//! when the new top step is rarer than the candidates, the list is rebuilt top-down instead.
//! A chain's list depends only on the chain and the root, so it is kept for the run: sibling
//! elements alike in their lower steps (cards, list items, table cells) share those levels.
//! Steps arrive interned (step::Step), so a chain is keyed by its step ids and written by
//! joining the steps' CSS.

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use super::index::Index;
use super::matcher::{Compound, chain_css};
use super::step::Step;
use crate::snapshot::{NodeId, Snapshot};

/// The elements still matching a chain, as (subject, the element matched by the chain's top).
/// While the chain is one step long the list stays the step's posting list, unfiltered: a
/// rarer prefix may make building it unnecessary.
struct Narrowing<'p> {
    lazy: Option<&'p [NodeId]>,
    set: Matches,
}

/// (subject, the element matched by the chain's top), shared between the cache and narrowings.
type Matches = Rc<Vec<(NodeId, NodeId)>>;

/// Each chain's narrowed list, by (root, the chain's step ids top first), for one run.
#[derive(Default)]
pub struct Chains(RefCell<BTreeMap<(u32, Vec<u32>), Matches>>);

type Parts = [Rc<Step>];

fn css(parts: &Parts) -> String {
    let mut out = String::new();
    for (i, s) in parts.iter().enumerate() {
        if i > 0 {
            out.push_str(" > ");
        }
        out.push_str(&s.css);
    }
    out
}

impl<'p> Narrowing<'p> {
    fn start(posting: &'p [NodeId]) -> Self {
        Self {
            lazy: Some(posting),
            set: Rc::new(Vec::new()),
        }
    }

    fn size(&self) -> usize {
        self.lazy.map_or(self.set.len(), <[NodeId]>::len)
    }

    /// Narrows to the chain `parts` (top first), whose top step was just prefixed: descends
    /// from the top step's matches when they are fewer, else moves each candidate up.
    fn prefixed(&mut self, c: &Ctx<'_, '_>, parts: &Parts) {
        let key = (c.root, parts.iter().map(|s| s.id).collect());
        if let Some(set) = c.chains.0.borrow().get(&key) {
            self.lazy = None;
            self.set = Rc::clone(set);
            return;
        }
        self.set = Rc::new(self.narrowed(c, parts));
        self.lazy = None;
        c.chains.0.borrow_mut().insert(key, Rc::clone(&self.set));
    }

    fn narrowed(&self, c: &Ctx<'_, '_>, parts: &Parts) -> Vec<(NodeId, NodeId)> {
        let (snap, top) = (c.snap, &parts[0].c);
        let posting = c.ix.candidates(c.root, top);
        if posting.len() < self.size() {
            return descend(snap, c.ix, posting, parts);
        }
        let first = &parts[1].c;
        let below: Vec<(NodeId, NodeId)> = match self.lazy {
            Some(lazy) => lazy
                .iter()
                .filter(|&&e| first.matches(snap, e))
                .map(|&e| (e, e))
                .collect(),
            None => self.set.to_vec(),
        };
        below
            .into_iter()
            .filter_map(|(e, at)| {
                let p = snap.dom_parent(at)?;
                top.matches(snap, p).then_some((e, p))
            })
            .collect()
    }

    /// `subject` is the chain's only step while the list is still lazy.
    fn unique(&self, snap: &Snapshot, subject: &Compound) -> bool {
        match self.lazy {
            Some(posting) => one_match(snap, posting, subject),
            None => self.set.len() == 1,
        }
    }
}

/// The subjects matching `parts` (top first), found from the top step's posting list down.
fn descend(
    snap: &Snapshot,
    ix: &Index<'_>,
    posting: &[NodeId],
    parts: &Parts,
) -> Vec<(NodeId, NodeId)> {
    let mut frontier: Vec<(NodeId, NodeId)> = posting
        .iter()
        .filter(|&&t| parts[0].c.matches(snap, t))
        .map(|&t| (t, t))
        .collect();
    for step in &parts[1..] {
        frontier = frontier
            .iter()
            .flat_map(|&(at, top)| ix.children(snap, at).iter().map(move |&c| (c, top)))
            .filter(|&(c, _)| step.c.matches(snap, c))
            .collect();
    }
    frontier
}

/// Exactly one element of `posting` matches `c`; stops at the second match.
fn one_match(snap: &Snapshot, posting: &[NodeId], c: &Compound) -> bool {
    let mut matching = posting.iter().filter(|&&e| c.matches(snap, e));
    matching.next().is_some() && matching.next().is_none()
}

const ROOT: &str = ":root";

/// What narrowing needs besides the chain: the snapshot, its index, the root and the cache.
struct Ctx<'a, 'x> {
    snap: &'x Snapshot,
    ix: &'x Index<'a>,
    chains: &'x Chains,
    root: u32,
}

/// `positioned` gives an element's step with `:nth-child` when a sibling shares it.
pub fn selector(
    snap: &Snapshot,
    ix: &Index<'_>,
    chains: &Chains,
    n: NodeId,
    positioned: impl Fn(NodeId) -> Rc<Step>,
) -> String {
    let first = positioned(n);
    let root = snap.root(n);
    if first.c.nth_child.is_some() {
        let mut bare = first.c.clone();
        bare.nth_child = None;
        if one_match(snap, ix.candidates(root, &bare), &bare) {
            return chain_css(&[bare]);
        }
    }
    let mut cands = Narrowing::start(ix.candidates(root, &first.c));
    if cands.unique(snap, &first.c) {
        return first.css.clone();
    }
    let c = Ctx {
        snap,
        ix,
        chains,
        root,
    };
    let mut parts = alloc::vec![Rc::clone(&first)];
    let mut cur = n;
    while let Some(p) = snap.dom_parent(cur) {
        parts.insert(0, positioned(p));
        cands.prefixed(&c, &parts);
        if cands.unique(snap, &parts[0].c) {
            return css(&parts);
        }
        cur = p;
    }
    String::from(ROOT)
}

/// `absolutePaths`: the positioned step of every element from the root's top element down.
pub fn absolute(
    snap: &Snapshot,
    ix: &Index<'_>,
    chains: &Chains,
    n: NodeId,
    positioned: impl Fn(NodeId) -> Rc<Step>,
) -> String {
    let first = positioned(n);
    let root = snap.root(n);
    let c = Ctx {
        snap,
        ix,
        chains,
        root,
    };
    let mut cands = Narrowing::start(ix.candidates(root, &first.c));
    let mut parts = alloc::vec![Rc::clone(&first)];
    let mut cur = n;
    while let Some(p) = snap.dom_parent(cur) {
        parts.insert(0, positioned(p));
        cands.prefixed(&c, &parts);
        cur = p;
    }
    if cands.unique(snap, &parts[0].c) {
        css(&parts)
    } else {
        String::from(ROOT)
    }
}
