//! Frame rules (docs/spec/rules-structure-media-frames-tables.md).

pub mod frame_focusable_content;
pub mod frame_title;
pub mod frame_title_unique;

use crate::page::Page;
use crate::snapshot::NodeId;

/// An HTML `<iframe>` or `<frame>`.
pub fn is_frame(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.is_html(n, "iframe") || snap.is_html(n, "frame")
}
