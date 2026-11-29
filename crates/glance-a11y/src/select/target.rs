//! The default `target` selector of one element within its own root
//! (docs/spec/results-selectors.md): unique id, then own features, then ancestors.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::matcher::{AttrOp, Complex, Compound};
use crate::snapshot::{NodeId, Snapshot};

/// The elements of one root, and how often each id, tag and class occurs among them.
pub struct RootIndex {
    pub elems: Vec<NodeId>,
    ids: BTreeMap<String, u32>,
    tags: BTreeMap<String, u32>,
    classes: BTreeMap<String, u32>,
}

impl RootIndex {
    pub fn build(snap: &Snapshot, root: u32) -> Self {
        let mut ix = Self {
            elems: Vec::new(),
            ids: BTreeMap::new(),
            tags: BTreeMap::new(),
            classes: BTreeMap::new(),
        };
        for n in snap
            .nodes()
            .filter(|&n| snap.is_element(n) && snap.root(n) == root)
        {
            ix.elems.push(n);
            *ix.tags.entry(String::from(snap.tag(n))).or_default() += 1;
            if let Some(id) = snap.attr(n, "id").filter(|id| !id.is_empty()) {
                *ix.ids.entry(String::from(id)).or_default() += 1;
            }
            for c in classes(snap, n) {
                *ix.classes.entry(String::from(c)).or_default() += 1;
            }
        }
        ix
    }

    pub fn id_is_unique(&self, id: &str) -> bool {
        !id.is_empty() && self.ids.get(id) == Some(&1)
    }

    fn unique(&self, snap: &Snapshot, sel: &Complex) -> bool {
        sel.count(snap, &self.elems, 2) == 1
    }
}

fn classes<'a>(snap: &'a Snapshot, n: NodeId) -> impl Iterator<Item = &'a str> + 'a {
    snap.attr(n, "class").unwrap_or("").split_ascii_whitespace()
}

const SKIPPED_ATTRS: [&str; 3] = ["id", "class", "style"];
const URL_ATTRS: [&str; 2] = ["href", "src"];

/// An attribute feature: URL attributes ending in a plain path segment match by suffix.
fn attr_feature(name: &str, value: &str) -> (String, AttrOp, String) {
    if URL_ATTRS.contains(&name) {
        let seg = value.rsplit('/').next().unwrap_or("");
        let plain = !seg.is_empty()
            && seg.len() < value.len()
            && seg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.');
        if plain {
            return (String::from(name), AttrOp::EndsWith, String::from(seg));
        }
    }
    (String::from(name), AttrOp::Equals, String::from(value))
}

/// Feature candidates in preference order: the tag when it is unique in the root, classes
/// (rarest first, accumulated), `tag[attr]` for each attribute, then the tag alone. A unique
/// tag first was observed for ancestor steps (`a > blink`, not `a[href$="one"] > blink`).
fn candidates(snap: &Snapshot, ix: &RootIndex, n: NodeId) -> Vec<Compound> {
    let tag = String::from(snap.tag(n));
    let mut out = Vec::new();
    if ix.tags.get(&tag) == Some(&1) {
        out.push(Compound {
            tag: Some(tag.clone()),
            ..Compound::default()
        });
    }
    let mut cls: Vec<(usize, &str)> = classes(snap, n).enumerate().collect();
    cls.sort_by_key(|&(i, c)| (ix.classes.get(c).copied().unwrap_or(0), i));
    let mut acc = Compound::default();
    for (_, c) in cls {
        acc.classes.push(String::from(c));
        out.push(acc.clone());
    }
    for (name, value) in snap.attrs(n).filter(|(k, _)| !SKIPPED_ATTRS.contains(k)) {
        out.push(Compound {
            tag: Some(tag.clone()),
            attrs: alloc::vec![attr_feature(name, value)],
            ..Compound::default()
        });
    }
    out.push(Compound {
        tag: Some(tag),
        ..Compound::default()
    });
    out
}

/// The feature selector matching the fewest elements (the first such in preference order). An
/// attribute every element with the tag shares does not distinguish and is skipped
/// (`img:nth-child(2)`, not `img[src="x.png"]:nth-child(2)`, when every image has that src).
fn best_feature(snap: &Snapshot, ix: &RootIndex, n: NodeId) -> Compound {
    let tag_count = ix.tags.get(snap.tag(n)).copied().unwrap_or(0) as usize;
    let mut best: Option<(usize, Compound)> = None;
    for c in candidates(snap, ix, n) {
        let count = Complex(alloc::vec![c.clone()]).count(snap, &ix.elems, usize::MAX);
        if !c.attrs.is_empty() && count >= tag_count {
            continue;
        }
        if best.as_ref().is_none_or(|(b, _)| count < *b) {
            best = Some((count, c));
        }
    }
    best.map(|(_, c)| c).unwrap_or_default()
}

/// Steps 1 and 2: a selector made of the element's own features, if one is unique.
fn own_unique(snap: &Snapshot, ix: &RootIndex, n: NodeId) -> Option<Complex> {
    if let Some(id) = snap.attr(n, "id").filter(|id| ix.id_is_unique(id)) {
        return Some(Complex(alloc::vec![Compound {
            id: Some(String::from(id)),
            ..Compound::default()
        }]));
    }
    if ix.tags.get(snap.tag(n)) == Some(&1) {
        return Some(Complex(alloc::vec![Compound {
            tag: Some(String::from(snap.tag(n))),
            ..Compound::default()
        }]));
    }
    for c in candidates(snap, ix, n) {
        let sel = Complex(alloc::vec![c]);
        if ix.unique(snap, &sel) {
            return Some(sel);
        }
    }
    let mut best = best_feature(snap, ix, n);
    best.nth_child = Some(snap.nth_child(n));
    let sel = Complex(alloc::vec![best]);
    ix.unique(snap, &sel).then_some(sel)
}

/// The element's selector in its root.
pub fn selector(snap: &Snapshot, ix: &RootIndex, n: NodeId) -> String {
    if let Some(sel) = own_unique(snap, ix, n) {
        return sel.to_css();
    }
    // A leaf with element siblings keeps its position when ancestors are prefixed
    // (`main > button:nth-child(1)`); an only child does not (`span > blink`).
    let mut leaf = best_feature(snap, ix, n);
    if snap.sibling_count(n) > 1 {
        leaf.nth_child = Some(snap.nth_child(n));
    }
    let mut parts = alloc::vec![leaf];
    let mut cur = n;
    while let Some(p) = snap.dom_parent(cur) {
        let mut with_feature = alloc::vec![best_feature(snap, ix, p)];
        with_feature.extend(parts.iter().cloned());
        let sel = Complex(with_feature.clone());
        if ix.unique(snap, &sel) {
            return sel.to_css();
        }
        if let Some(Complex(mut own)) = own_unique(snap, ix, p) {
            own.extend(parts.iter().cloned());
            let sel = Complex(own);
            if ix.unique(snap, &sel) {
                return sel.to_css();
            }
        }
        parts = with_feature;
        cur = p;
    }
    if let Some(last) = parts.last_mut() {
        last.nth_child = Some(snap.nth_child(n));
    }
    Complex(parts).to_css()
}
