//! One element's step: the compound selector a target uses for it (docs/design/10-selectors.md,
//! "Steps"). A unique id wins; otherwise up to three of the element's rarest features, each
//! rarer than its tag; the tag is written only when no class was chosen.

use alloc::string::String;
use alloc::vec::Vec;

use super::feature;
use super::index::{Index, classes_of, tag_of};
use super::matcher::{AttrOp, Compound};
use crate::snapshot::{NodeId, Snapshot};

enum Kind<'s> {
    Class(&'s str),
    Attr(&'s str, AttrOp, String),
}

struct Feature<'s> {
    count: u32,
    kind: Kind<'s>,
}

/// The candidate features, classes then attributes in source order, each rarer than the tag.
fn features<'s>(snap: &'s Snapshot, ix: &Index<'_>, n: NodeId, tag_count: u32) -> Vec<Feature<'s>> {
    let mut out: Vec<Feature<'s>> = Vec::new();
    for c in classes_of(snap, n) {
        let count = ix.class_count(c);
        if count < tag_count {
            out.push(Feature {
                count,
                kind: Kind::Class(c),
            });
        }
    }
    for (name, value) in snap.attrs(n).filter(|(k, v)| feature::usable(k, v)) {
        let (op, v) = feature::of(name, value);
        let count = ix.feature_count(name, op, v.clone());
        if count < tag_count {
            out.push(Feature {
                count,
                kind: Kind::Attr(name, op, v),
            });
        }
    }
    out
}

/// The element's step without position.
pub fn step(snap: &Snapshot, ix: &Index<'_>, n: NodeId) -> Compound {
    let root = snap.root(n);
    if let Some(id) = snap.attr(n, "id").filter(|id| ix.id_is_unique(root, id)) {
        return Compound {
            id: Some(String::from(id)),
            ..Compound::default()
        };
    }
    let tag = tag_of(snap, n);
    let mut feats = features(snap, ix, n, ix.tag_count(&tag));
    // Stable: ties keep classes before attributes, each in source order.
    feats.sort_by_key(|f| f.count);
    let mut c = Compound::default();
    for f in feats.into_iter().take(feature::MAX_FEATURES) {
        match f.kind {
            Kind::Class(cl) => c.classes.push(String::from(cl)),
            Kind::Attr(name, op, v) => c.attrs.push((String::from(name), op, v)),
        }
        if f.count == 1 {
            break;
        }
    }
    if c.classes.is_empty() {
        c.tag = Some(tag.into_owned());
    }
    c
}

/// A positioned step as targets use it: its CSS, written once, and an id shared by every
/// step with the same CSS in the run, so chains compare by ids.
pub struct Step {
    pub c: Compound,
    pub css: String,
    pub id: u32,
}

/// The step with `:nth-child` added when a DOM sibling also matches it.
pub fn positioned(snap: &Snapshot, ix: &Index<'_>, n: NodeId) -> Compound {
    let mut c = step(snap, ix, n);
    if c.id.is_none() {
        let same = ix
            .siblings(snap, n)
            .iter()
            .filter(|&&s| c.matches(snap, s))
            .take(2)
            .count();
        if same > 1 {
            c.nth_child = Some(snap.nth_child(n));
        }
    }
    c
}
