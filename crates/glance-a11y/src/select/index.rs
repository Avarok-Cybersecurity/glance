//! One pass over the snapshot for selector generation: how often each tag, class and feature
//! occurs in the whole flattened tree (the counts that rank features), how often each id
//! occurs per root, and per-root posting lists that let a uniqueness check visit only the
//! elements that could match (docs/design/10-selectors.md, "Counting").

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::feature;
use super::matcher::{AttrOp, Compound};
use crate::generated::snapshot_columns::NONE;
use crate::snapshot::{NodeId, Snapshot};

/// An element's tag as selectors write it: lower-case (`clippath`, not `clipPath`).
pub fn tag_of(snap: &Snapshot, n: NodeId) -> Cow<'_, str> {
    let t = snap.tag(n);
    if t.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(t.to_ascii_lowercase())
    } else {
        Cow::Borrowed(t)
    }
}

/// The element's classes, first occurrence of each, in order.
pub fn classes_of(snap: &Snapshot, n: NodeId) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for c in snap.attr(n, "class").unwrap_or("").split_ascii_whitespace() {
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

type FeatKey<'a> = (&'a str, AttrOp, String);

pub struct Index<'a> {
    tags: BTreeMap<Cow<'a, str>, u32>,
    classes: BTreeMap<&'a str, u32>,
    feats: BTreeMap<FeatKey<'a>, u32>,
    by_id: BTreeMap<(u32, &'a str), Vec<NodeId>>,
    by_tag: BTreeMap<(u32, Cow<'a, str>), Vec<NodeId>>,
    by_tag_nth: BTreeMap<(u32, Cow<'a, str>, u32), Vec<NodeId>>,
    by_class: BTreeMap<(u32, &'a str), Vec<NodeId>>,
    by_attr: BTreeMap<(u32, &'a str, &'a str), Vec<NodeId>>,
    by_tail: BTreeMap<(u32, &'a str, &'a str), Vec<NodeId>>,
    siblings: BTreeMap<(u32, u32), Vec<NodeId>>,
}

impl<'a> Index<'a> {
    pub fn build(snap: &'a Snapshot) -> Self {
        let mut ix = Self {
            tags: BTreeMap::new(),
            classes: BTreeMap::new(),
            feats: BTreeMap::new(),
            by_id: BTreeMap::new(),
            by_tag: BTreeMap::new(),
            by_tag_nth: BTreeMap::new(),
            by_class: BTreeMap::new(),
            by_attr: BTreeMap::new(),
            by_tail: BTreeMap::new(),
            siblings: BTreeMap::new(),
        };
        for n in snap.nodes().filter(|&n| snap.is_element(n)) {
            ix.add(snap, n);
        }
        ix
    }

    fn add(&mut self, snap: &'a Snapshot, n: NodeId) {
        let root = snap.root(n);
        let tag = tag_of(snap, n);
        *self.tags.entry(tag.clone()).or_default() += 1;
        self.by_tag.entry((root, tag.clone())).or_default().push(n);
        let nth = snap.nth_child(n);
        self.by_tag_nth.entry((root, tag, nth)).or_default().push(n);
        let parent = snap.dom_parent(n).map_or(NONE, |p| p.0);
        self.siblings.entry((parent, root)).or_default().push(n);
        if let Some(id) = snap.attr(n, "id").filter(|id| !id.is_empty()) {
            self.by_id.entry((root, id)).or_default().push(n);
        }
        for c in classes_of(snap, n) {
            *self.classes.entry(c).or_default() += 1;
            self.by_class.entry((root, c)).or_default().push(n);
        }
        // Only attributes a step can name are indexed: `[name=v]` steps come from usable
        // attributes and match only equal (so usable) values; `[name$=v]` steps match values
        // visible to uniqueness checks (feature.rs).
        for (name, value) in snap.attrs(n).filter(|(k, _)| feature::usable_name(k)) {
            if feature::usable(name, value) {
                self.by_attr.entry((root, name, value)).or_default().push(n);
                let (op, v) = feature::of(name, value);
                *self.feats.entry((name, op, v)).or_default() += 1;
            }
            if let Some(t) = tail(value).filter(|_| feature::visible(name, value)) {
                self.by_tail.entry((root, name, t)).or_default().push(n);
            }
        }
    }

    pub fn tag_count(&self, tag: &str) -> u32 {
        self.tags.get(tag).copied().unwrap_or(0)
    }

    pub fn class_count(&self, class: &str) -> u32 {
        self.classes.get(class).copied().unwrap_or(0)
    }

    pub fn feature_count(&self, name: &str, op: AttrOp, value: String) -> u32 {
        self.feats.get(&(name, op, value)).copied().unwrap_or(0)
    }

    pub fn id_is_unique(&self, root: u32, id: &str) -> bool {
        !id.is_empty() && self.by_id.get(&(root, id)).is_some_and(|v| v.len() == 1)
    }

    /// The element and its DOM siblings that are in the snapshot.
    pub fn siblings(&self, snap: &Snapshot, n: NodeId) -> &[NodeId] {
        let parent = snap.dom_parent(n).map_or(NONE, |p| p.0);
        self.siblings
            .get(&(parent, snap.root(n)))
            .map_or(&[], Vec::as_slice)
    }

    /// The DOM element children of `n` that are in the snapshot.
    pub fn children(&self, snap: &Snapshot, n: NodeId) -> &[NodeId] {
        posting(&self.siblings, &(n.0, snap.root(n)))
    }

    /// The shortest posting list in `root` that holds every element `c` can match.
    pub fn candidates<'s>(&'s self, root: u32, c: &'s Compound) -> &'s [NodeId] {
        let mut lists: Vec<&[NodeId]> = Vec::new();
        if let Some(id) = &c.id {
            lists.push(posting(&self.by_id, &(root, id.as_str())));
        }
        if let Some(t) = &c.tag {
            lists.push(posting(&self.by_tag, &(root, Cow::Borrowed(t.as_str()))));
            if let Some(k) = c.nth_child {
                let key = (root, Cow::Borrowed(t.as_str()), k);
                lists.push(posting(&self.by_tag_nth, &key));
            }
        }
        for cl in &c.classes {
            lists.push(posting(&self.by_class, &(root, cl.as_str())));
        }
        for (name, op, v) in &c.attrs {
            let key = (root, name.as_str(), v.as_str());
            match op {
                AttrOp::Equals => lists.push(posting(&self.by_attr, &key)),
                AttrOp::EndsWith => {
                    let t = tail(v).unwrap_or("");
                    lists.push(posting(&self.by_tail, &(root, name.as_str(), t)));
                }
            }
        }
        lists.into_iter().min_by_key(|l| l.len()).unwrap_or(&[])
    }
}

/// The last two characters: every value ending with a suffix shares the suffix's (suffixes
/// are at least two characters long), so `$=` checks need only visit one bucket.
fn tail(v: &str) -> Option<&str> {
    let (i, _) = v.char_indices().rev().nth(1)?;
    Some(&v[i..])
}

/// A posting list, empty when absent. Generic so the map's key lifetime can shrink to the
/// lookup key's while the list keeps the map's borrow.
fn posting<'m, K: Ord>(map: &'m BTreeMap<K, Vec<NodeId>>, key: &K) -> &'m [NodeId] {
    map.get(key).map_or(&[], Vec::as_slice)
}
