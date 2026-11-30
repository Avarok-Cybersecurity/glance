//! Document rules (docs/spec/rules-structure-media-document.md).

pub mod bypass;
pub mod document_title;
pub mod html_has_lang;
pub mod html_lang_valid;
pub mod html_xml_lang_mismatch;
pub mod meta_refresh;
pub mod valid_lang;

use crate::engine::rule::CheckError;
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The `<html>` element at the root of the document.
pub fn is_document_html(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.parent(n).is_none() && snap.root(n) == 0 && snap.is_html(n, "html")
}

/// The document rules' applicability: the root `<html>`, unless it is hidden from assistive
/// technology (`aria-hidden="true"` on it, or a modal dialog open below it): differential cases
/// aria-hidden-body/06 and aria-hidden-focus/21 in default mode.
pub fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(is_document_html(page, n) && !is_hidden_for_at(page, n)?)
}
