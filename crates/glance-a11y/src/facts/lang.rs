//! The language of a node (docs/spec/concepts-focus-lang.md; HTML "the lang and xml:lang
//! attributes"): the nearest declaration on the node or a flattened-tree ancestor. On an HTML
//! element only `lang` declares it (the HTML parser never puts `xml:lang` in the XML namespace);
//! on foreign (SVG, MathML) elements, where it does, `xml:lang` wins over `lang`. Validation is
//! `crate::lang`.

use super::name::collapse_whitespace;
use super::visibility::is_hidden_for_everyone;
use crate::generated::snapshot_columns::NS_HTML;
use crate::host::HostError;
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

/// Whether some text inherits its language from `n` (ACT "text inheriting its programmatic
/// language"): a text node or an `<img>` with a non-empty `alt`, `n` itself included, that is
/// not hidden for everyone and has no element between it and `n` with a non-empty `lang`
/// (white space alone counts as a value; `xml:lang` does not stop the search). Content hidden
/// only from assistive technology still counts (differential valid-lang/16-25).
pub fn has_own_language_text(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    let snap = page.snapshot();
    let alt = snap.is_html(n, "img") && snap.attr(n, "alt").is_some_and(|a| !a.trim().is_empty());
    if alt && !is_hidden_for_everyone(page, n)? {
        return Ok(true);
    }
    for c in snap.children(n) {
        let found = if !snap.is_element(c) {
            !collapse_whitespace(snap.text(c)).is_empty() && !is_hidden_for_everyone(page, c)?
        } else {
            !snap.attr(c, "lang").is_some_and(|v| !v.is_empty()) && has_own_language_text(page, c)?
        };
        if found {
            return Ok(true);
        }
    }
    Ok(false)
}
