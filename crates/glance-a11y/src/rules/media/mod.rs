//! Media rules (docs/spec/rules-structure-media-media.md).

pub mod audio_caption;
pub mod no_autoplay_audio;
pub mod video_caption;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Tri};
use crate::page::Page;
use crate::snapshot::NodeId;

/// Flattened-tree descendants of `n`, in document order.
fn descendants<'p>(page: &'p Page<'_>, n: NodeId) -> impl Iterator<Item = NodeId> + 'p {
    let snap = page.snapshot();
    snap.nodes()
        .skip(n.idx() + 1)
        .take_while(move |&d| snap.ancestors(d).any(|a| a == n))
}

fn caption(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let has = descendants(page, n).any(|c| {
        snap.is_html(c, "track")
            && snap
                .attr(c, "kind")
                .is_some_and(|k| k.eq_ignore_ascii_case("captions"))
    });
    Ok(CheckOutcome::bare(if has {
        Tri::False
    } else {
        Tri::Undefined
    }))
}

/// (none) Cannot tell whether the media is captioned unless it has a `<track>` descendant whose
/// `kind` is `captions` (ASCII case-insensitive), in which case it does not fire. A track
/// without `kind` is a subtitles track. Data null.
pub const CAPTION: Check = Check {
    id: "caption",
    evaluate: caption,
};
