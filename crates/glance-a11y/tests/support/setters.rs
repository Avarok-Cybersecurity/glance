//! Per-node column setters for [`Builder`]; everything left unset takes the DOM default.

use glance_a11y::snapshot::NodeId;

use super::Builder;

impl Builder {
    /// Sets the DOM `value` property of an input or textarea.
    pub fn value(&mut self, n: NodeId, v: &str) {
        self.values.insert(n.0, v.to_string());
    }

    /// Marks an option as selected.
    pub fn select(&mut self, n: NodeId) {
        self.selected.push(n.0);
    }

    /// Sets an input's check state column (1 checked, 2 indeterminate).
    pub fn check(&mut self, n: NodeId, state: u8) {
        self.checked.insert(n.0, state);
    }

    /// Marks an element as matching `:modal` (a dialog opened with `showModal`).
    pub fn modal(&mut self, n: NodeId) {
        self.modal.push(n.0);
    }

    /// Adds an attribute to an element built earlier (the `body` that `page` made, say).
    pub fn set_attr(&mut self, n: NodeId, name: &str, value: &str) {
        self.attrs[n.0 as usize].push((name.to_string(), value.to_string()));
    }

    /// Sets an element's namespace (`NS_SVG`, `NS_MATHML`, ...); HTML otherwise.
    pub fn ns(&mut self, n: NodeId, ns: u8) {
        self.namespaces.insert(n.0, ns);
    }

    /// Exposes ElementInternals values on an element: `role` and ARIA attribute names.
    pub fn internals(&mut self, n: NodeId, pairs: &[(&str, &str)]) {
        let row = self.internals.entry(n.0).or_default();
        row.extend(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())));
    }
}
