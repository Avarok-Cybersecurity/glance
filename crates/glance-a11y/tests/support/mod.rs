//! Test support: a builder for hand-made snapshots and a Host that answers from maps (filled
//! by hand or from a recording). Dev-only; never compiled into the library.
#![allow(dead_code, unused_imports)]

pub mod contrast;
pub mod outcome;
pub mod recorded;
pub mod replay;
pub mod rule_pages;
pub mod rules;
mod setters;
pub mod style;
pub mod text;

use std::collections::BTreeMap;

use glance_a11y::generated::snapshot_columns::{
    AttrsTable, DocumentTable, InternalsTable, KIND_ELEMENT, KIND_TEXT, NONE, NS_HTML, NodesTable,
    RootsTable, Tables,
};
use glance_a11y::snapshot::{NodeId, Snapshot, StringTable};

pub use replay::ReplayHost;

/// Builds a light-DOM snapshot; every node's DOM parent is its flattened parent.
#[derive(Default)]
pub struct Builder {
    strings: Vec<String>,
    ids: BTreeMap<String, u32>,
    parents: Vec<Option<u32>>,
    tags: Vec<Option<String>>,
    data: Vec<Option<String>>,
    attrs: Vec<Vec<(String, String)>>,
    title: String,
    out_of_context: Vec<u32>,
    values: BTreeMap<u32, String>,
    selected: Vec<u32>,
    checked: BTreeMap<u32, u8>,
    modal: Vec<u32>,
    namespaces: BTreeMap<u32, u8>,
    node_roots: BTreeMap<u32, u32>,
    shadow_hosts: Vec<u32>,
    internals: BTreeMap<u32, Vec<(String, String)>>,
}

impl Builder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn el(&mut self, parent: Option<NodeId>, tag: &str, attrs: &[(&str, &str)]) -> NodeId {
        self.push(parent, Some(tag), None, attrs)
    }

    pub fn text(&mut self, parent: NodeId, data: &str) -> NodeId {
        self.push(Some(parent), None, Some(data), &[])
    }

    pub fn title(&mut self, title: &str) {
        self.title = title.to_string();
    }

    /// Attaches an open shadow root to `host`; returns its root row.
    pub fn shadow(&mut self, host: NodeId) -> u32 {
        self.shadow_hosts.push(host.0);
        self.shadow_hosts.len() as u32
    }

    /// Places `n` in a shadow root returned by `shadow` (its children must be placed too).
    pub fn in_root(&mut self, n: NodeId, root: u32) {
        self.node_roots.insert(n.0, root);
    }

    pub fn exclude(&mut self, n: NodeId) {
        self.out_of_context.push(n.0);
    }

    fn push(
        &mut self,
        parent: Option<NodeId>,
        tag: Option<&str>,
        data: Option<&str>,
        attrs: &[(&str, &str)],
    ) -> NodeId {
        self.parents.push(parent.map(|p| p.0));
        self.tags.push(tag.map(str::to_string));
        self.data.push(data.map(str::to_string));
        self.attrs.push(
            attrs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        );
        NodeId(self.parents.len() as u32 - 1)
    }

    fn intern(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.ids.get(s) {
            return id;
        }
        self.strings.push(s.to_string());
        let id = self.strings.len() as u32 - 1;
        self.ids.insert(s.to_string(), id);
        id
    }

    pub fn build(mut self) -> Snapshot {
        let n = self.parents.len();
        let mut t = Tables {
            nodes: NodesTable {
                kind: vec![],
                parent: vec![],
                root: vec![],
                tag: vec![],
                ns: vec![],
                data: vec![],
                attr_start: vec![],
                attr_count: vec![],
                dom_parent: vec![],
                nth_child: vec![],
                nth_of_type: vec![],
                siblings: vec![],
                same_type: vec![],
                ctx: vec![],
                tab_index: vec![],
                content_editable: vec![],
                value: vec![],
                selected: vec![],
                checked: vec![],
                modal: vec![],
            },
            attrs: AttrsTable {
                name: vec![],
                value: vec![],
            },
            roots: RootsTable {
                host: std::iter::once(NONE)
                    .chain(self.shadow_hosts.iter().copied())
                    .collect(),
            },
            document: DocumentTable { title: vec![] },
            internals: InternalsTable {
                node: vec![],
                name: vec![],
                value: vec![],
            },
        };
        let title = self.title.clone();
        t.document.title.push(self.intern(&title));
        for i in 0..n {
            let elem = self.tags[i].is_some();
            let parent = self.parents[i];
            let sibs: Vec<usize> = (0..n)
                .filter(|&j| self.parents[j] == parent && self.tags[j].is_some())
                .collect();
            let same: Vec<usize> = sibs
                .iter()
                .copied()
                .filter(|&j| self.tags[j] == self.tags[i])
                .collect();
            let nd = &mut t.nodes;
            nd.kind.push(if elem { KIND_ELEMENT } else { KIND_TEXT });
            nd.parent.push(parent.unwrap_or(NONE));
            let root = self.node_roots.get(&(i as u32)).copied().unwrap_or(0);
            let parent_root = parent.map_or(0, |p| self.node_roots.get(&p).copied().unwrap_or(0));
            nd.root.push(root);
            nd.ns
                .push(self.namespaces.get(&(i as u32)).copied().unwrap_or(NS_HTML));
            nd.attr_start.push(t.attrs.name.len() as u32);
            nd.attr_count.push(self.attrs[i].len() as u32);
            let same_root = root == parent_root;
            nd.dom_parent.push(if elem && same_root {
                parent.unwrap_or(NONE)
            } else {
                NONE
            });
            let pos = |v: &[usize]| v.iter().position(|&j| j == i).map_or(0, |p| p as u32 + 1);
            nd.nth_child.push(if elem { pos(&sibs) } else { 0 });
            nd.nth_of_type.push(if elem { pos(&same) } else { 0 });
            nd.siblings.push(if elem { sibs.len() as u32 } else { 0 });
            nd.same_type.push(if elem { same.len() as u32 } else { 0 });
            nd.ctx
                .push(u8::from(!self.out_of_context.contains(&(i as u32))));
            nd.tab_index.push(-1);
            nd.content_editable.push(0);
            nd.selected
                .push(u8::from(self.selected.contains(&(i as u32))));
            nd.checked
                .push(self.checked.get(&(i as u32)).copied().unwrap_or(0));
            nd.modal.push(u8::from(self.modal.contains(&(i as u32))));
            let tag = self.tags[i].clone();
            let data = self.data[i].clone();
            let tag_id = tag.map_or(NONE, |s| self.intern(&s));
            let data_id = data.map_or(NONE, |s| self.intern(&s));
            // As the DOM: an input's value defaults to its value attribute, a textarea's to "".
            let value =
                self.values
                    .get(&(i as u32))
                    .cloned()
                    .or_else(|| match self.tags[i].as_deref() {
                        Some("input") => Some(
                            self.attrs[i]
                                .iter()
                                .find(|(k, _)| k == "value")
                                .map_or(String::new(), |(_, v)| v.clone()),
                        ),
                        Some("textarea") => Some(String::new()),
                        _ => None,
                    });
            let value_id = value.map_or(NONE, |s| self.intern(&s));
            t.nodes.value.push(value_id);
            t.nodes.tag.push(tag_id);
            t.nodes.data.push(data_id);
            for (k, v) in self.attrs[i].clone() {
                let (k, v) = (self.intern(&k), self.intern(&v));
                t.attrs.name.push(k);
                t.attrs.value.push(v);
            }
        }
        for (node, pairs) in self.internals.clone() {
            for (k, v) in pairs {
                let (k, v) = (self.intern(&k), self.intern(&v));
                t.internals.node.push(node);
                t.internals.name.push(k);
                t.internals.value.push(v);
            }
        }
        Snapshot::from_parts(t, StringTable::from_strings(&self.strings).unwrap()).unwrap()
    }
}

/// `<html lang?><head><title?></head><body>` with the body returned for content.
pub fn page(lang: Option<&str>) -> (Builder, NodeId) {
    let mut b = Builder::new();
    let attrs: Vec<(&str, &str)> = lang.map(|l| vec![("lang", l)]).unwrap_or_default();
    let html = b.el(None, "html", &attrs);
    b.el(Some(html), "head", &[]);
    let body = b.el(Some(html), "body", &[]);
    (b, body)
}

/// Runs `f` over a Page of `snap` answered by `host`.
pub fn with_page<R>(
    snap: &Snapshot,
    host: &mut ReplayHost,
    f: impl FnOnce(&glance_a11y::page::Page<'_>) -> R,
) -> R {
    let page = glance_a11y::page::Page::new(snap, host);
    f(&page)
}
