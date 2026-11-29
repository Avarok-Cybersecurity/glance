//! The language of a node (docs/spec/concepts-focus-lang.md; HTML "the lang and xml:lang
//! attributes"): the nearest declaration on the node or a flattened-tree ancestor. On an HTML
//! element only `lang` declares it (the HTML parser never puts `xml:lang` in the XML namespace);
//! on foreign (SVG, MathML) elements, where it does, `xml:lang` wins over `lang`. Validation is
//! `crate::lang`.

use crate::generated::snapshot_columns::NS_HTML;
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
        .find_map(|a| {
            let xml = (snap.namespace(a) != NS_HTML)
                .then(|| snap.attr(a, "xml:lang"))
                .flatten();
            xml.or_else(|| snap.attr(a, "lang"))
        })
}
