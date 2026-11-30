//! The small selector subset glance generates (type, id, class, attribute `=`/`$=`,
//! `:nth-child`, child combinator), matched over the arena to test uniqueness. Attribute
//! values too long to be features are invisible to matching (feature::visible).

use alloc::string::String;
use alloc::vec::Vec;

use super::{escape, feature};
use crate::snapshot::{NodeId, Snapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AttrOp {
    Equals,
    EndsWith,
}

/// One compound selector.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Compound {
    pub tag: Option<String>,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attrs: Vec<(String, AttrOp, String)>,
    pub nth_child: Option<u32>,
}

impl Compound {
    pub fn matches(&self, snap: &Snapshot, n: NodeId) -> bool {
        if !snap.is_element(n) || self.nth_child.is_some_and(|k| snap.nth_child(n) != k) {
            return false;
        }
        if self
            .tag
            .as_deref()
            .is_some_and(|t| !t.eq_ignore_ascii_case(snap.tag(n)))
        {
            return false;
        }
        if self
            .id
            .as_deref()
            .is_some_and(|id| snap.attr(n, "id") != Some(id))
        {
            return false;
        }
        if !self.classes.is_empty() {
            let have = snap.attr(n, "class").unwrap_or("");
            if !self
                .classes
                .iter()
                .all(|c| have.split_ascii_whitespace().any(|h| h == c))
            {
                return false;
            }
        }
        let attr_ok = |(name, op, v): &(String, AttrOp, String)| match snap.attr(n, name) {
            Some(a) if feature::visible(name, a) => match op {
                AttrOp::Equals => a == v,
                AttrOp::EndsWith => !v.is_empty() && a.ends_with(v.as_str()),
            },
            _ => false,
        };
        self.attrs.iter().all(attr_ok)
    }

    pub fn write(&self, out: &mut String) {
        if let Some(t) = &self.tag {
            out.push_str(&escape::ident(t));
        }
        if let Some(id) = &self.id {
            out.push('#');
            out.push_str(&escape::ident(id));
        }
        for c in &self.classes {
            out.push('.');
            out.push_str(&escape::ident(c));
        }
        for (name, op, v) in &self.attrs {
            out.push('[');
            out.push_str(&escape::ident(name));
            out.push_str(if *op == AttrOp::EndsWith { "$=" } else { "=" });
            out.push_str(&escape::string(v));
            out.push(']');
        }
        if let Some(k) = self.nth_child {
            out.push_str(&alloc::format!(":nth-child({k})"));
        }
    }
}

/// Compounds joined by child combinators; the last one is the subject.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Complex(pub Vec<Compound>);

impl Complex {
    pub fn matches(&self, snap: &Snapshot, n: NodeId) -> bool {
        let mut cur = Some(n);
        for part in self.0.iter().rev() {
            match cur {
                Some(c) if part.matches(snap, c) => cur = snap.dom_parent(c),
                _ => return false,
            }
        }
        true
    }

    /// Number of elements in `elems` that match, counting no further than `limit`.
    pub fn count(&self, snap: &Snapshot, elems: &[NodeId], limit: usize) -> usize {
        elems
            .iter()
            .filter(|&&e| self.matches(snap, e))
            .take(limit)
            .count()
    }

    pub fn to_css(&self) -> String {
        chain_css(&self.0)
    }
}

/// Compounds joined by child combinators, as CSS.
pub fn chain_css(parts: &[Compound]) -> String {
    let mut out = String::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            out.push_str(" > ");
        }
        part.write(&mut out);
    }
    out
}
