//! The language of a node (docs/spec/concepts-focus-lang.md): the nearest `xml:lang` or `lang`
//! on the node or a flattened-tree ancestor (`xml:lang` wins on the same element, as in HTML).
//! Validation is `crate::lang`.

use crate::page::Page;
use crate::snapshot::NodeId;

pub use crate::lang::is_valid_lang;

/// The inherited language value, as written (an empty value declares "unknown" and stops the
/// search); `None` when no element up to the root declares one.
pub fn lang_of<'a>(page: &Page<'a>, n: NodeId) -> Option<&'a str> {
    let snap = page.snapshot();
    core::iter::once(n)
        .chain(snap.ancestors(n))
        .filter(|&a| snap.is_element(a))
        .find_map(|a| snap.attr(a, "xml:lang").or_else(|| snap.attr(a, "lang")))
}
