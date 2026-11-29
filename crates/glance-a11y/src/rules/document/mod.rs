//! Document rules (docs/spec/rules-structure-media-document.md).

pub mod bypass;
pub mod document_title;
pub mod html_has_lang;
pub mod html_lang_valid;
pub mod html_xml_lang_mismatch;
pub mod meta_refresh;
pub mod valid_lang;

use crate::page::Page;
use crate::snapshot::NodeId;

/// The `<html>` element at the root of the document.
pub fn is_document_html(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.parent(n).is_none() && snap.root(n) == 0 && snap.is_html(n, "html")
}
