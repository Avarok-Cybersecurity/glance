//! Document rules (docs/spec/rules-structure-media-document.md).

pub mod document_title;
pub mod html_has_lang;

use crate::page::Page;
use crate::snapshot::NodeId;

/// The `<html>` element at the root of the document.
pub fn is_document_html(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.parent(n).is_none() && snap.root(n) == 0 && snap.is_html(n, "html")
}
