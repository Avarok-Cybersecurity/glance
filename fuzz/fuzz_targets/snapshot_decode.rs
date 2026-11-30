//! Any bytes: decoding never panics, and a snapshot that decodes can be walked through every
//! accessor without panicking (from_parts validates every cross-reference, so the accessors
//! index without checks) and without looping (ancestor chains end).
#![no_main]

use glance_a11y::snapshot::Snapshot;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(snap) = Snapshot::from_bytes(data) else {
        return;
    };
    let _ = snap.document_title();
    let _ = snap.has_shadow_roots();
    for n in snap.nodes() {
        let _ = (
            snap.is_element(n),
            snap.tag(n),
            snap.namespace(n),
            snap.text(n),
        );
        let _ = (
            snap.value(n),
            snap.selected(n),
            snap.check_state(n),
            snap.is_modal(n),
        );
        let _ = (
            snap.in_context(n),
            snap.dom_parent(n),
            snap.root_host(snap.root(n)),
        );
        let _ = (
            snap.nth_child(n),
            snap.nth_of_type(n),
            snap.sibling_count(n),
            snap.same_type_count(n),
        );
        for (k, v) in snap.attrs(n) {
            assert!(snap.attr(n, k).is_some(), "{k}={v}");
        }
        assert!(
            snap.ancestors(n).count() < snap.len(),
            "ancestor chain of {n:?} does not end"
        );
        assert!(snap.children(n).count() < snap.len());
    }
});
