//! `target` within one root (docs/design/10-selectors.md, "Targets"): the element's step if
//! unique, then with its position, then with ancestor steps prefixed one at a time; `:root`
//! when even the full chain is not unique. The absolute form is the full chain of positioned
//! steps. Uniqueness narrows one candidate list level by level, so no step rescans the root;
//! when the new top step is rarer than the candidates, the list is rebuilt top-down instead.

use alloc::string::String;
use alloc::vec::Vec;

use super::index::Index;
use super::matcher::{Complex, Compound};
use crate::snapshot::{NodeId, Snapshot};

/// The elements still matching a chain, as (subject, the element matched by the chain's top).
/// While the chain is one step long the list stays the step's posting list, unfiltered: a
/// rarer prefix may make building it unnecessary.
struct Narrowing<'p> {
    lazy: Option<&'p [NodeId]>,
    set: Vec<(NodeId, NodeId)>,
}

impl<'p> Narrowing<'p> {
    fn start(posting: &'p [NodeId]) -> Self {
        Self {
            lazy: Some(posting),
            set: Vec::new(),
        }
    }

    fn size(&self) -> usize {
        self.lazy.map_or(self.set.len(), <[NodeId]>::len)
    }

    /// Narrows to the chain `parts` (top first), whose top step was just prefixed: descends
    /// from the top step's matches when they are fewer, else moves each candidate up.
    fn prefixed(&mut self, snap: &Snapshot, ix: &Index<'_>, root: u32, parts: &[Compound]) {
        let top = &parts[0];
        let posting = ix.candidates(root, top);
        if posting.len() < self.size() {
            self.lazy = None;
            self.set = descend(snap, ix, posting, parts);
            return;
        }
        if let Some(lazy) = self.lazy.take() {
            let first = &parts[1];
            self.set = lazy
                .iter()
                .filter(|&&e| first.matches(snap, e))
                .map(|&e| (e, e))
                .collect();
        }
        self.set = self
            .set
            .iter()
            .filter_map(|&(e, at)| {
                let p = snap.dom_parent(at)?;
                top.matches(snap, p).then_some((e, p))
            })
            .collect();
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
    parts: &[Compound],
) -> Vec<(NodeId, NodeId)> {
    let mut frontier: Vec<(NodeId, NodeId)> = posting
        .iter()
        .filter(|&&t| parts[0].matches(snap, t))
        .map(|&t| (t, t))
        .collect();
    for step in &parts[1..] {
        frontier = frontier
            .iter()
            .flat_map(|&(at, top)| ix.children(snap, at).iter().map(move |&c| (c, top)))
            .filter(|&(c, _)| step.matches(snap, c))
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

fn css(parts: Vec<Compound>) -> String {
    Complex(parts).to_css()
}

/// `positioned` gives an element's step with `:nth-child` when a sibling shares it.
pub fn selector(
    snap: &Snapshot,
    ix: &Index<'_>,
    n: NodeId,
    positioned: impl Fn(NodeId) -> Compound,
) -> String {
    let first = positioned(n);
    let mut bare = first.clone();
    bare.nth_child = None;
    let root = snap.root(n);
    if one_match(snap, ix.candidates(root, &bare), &bare) {
        return css(alloc::vec![bare]);
    }
    let mut cands = Narrowing::start(ix.candidates(root, &first));
    if cands.unique(snap, &first) {
        return css(alloc::vec![first]);
    }
    let mut parts = alloc::vec![first.clone()];
    let mut cur = n;
    while let Some(p) = snap.dom_parent(cur) {
        parts.insert(0, positioned(p));
        cands.prefixed(snap, ix, root, &parts);
        if cands.unique(snap, &parts[0]) {
            return css(parts);
        }
        cur = p;
    }
    String::from(ROOT)
}

/// `absolutePaths`: the positioned step of every element from the root's top element down.
pub fn absolute(
    snap: &Snapshot,
    ix: &Index<'_>,
    n: NodeId,
    positioned: impl Fn(NodeId) -> Compound,
) -> String {
    let first = positioned(n);
    let root = snap.root(n);
    let mut cands = Narrowing::start(ix.candidates(root, &first));
    let mut parts = alloc::vec![first.clone()];
    let mut cur = n;
    while let Some(p) = snap.dom_parent(cur) {
        parts.insert(0, positioned(p));
        cands.prefixed(snap, ix, root, &parts);
        cur = p;
    }
    if cands.unique(snap, &parts[0]) {
        css(parts)
    } else {
        String::from(ROOT)
    }
}
