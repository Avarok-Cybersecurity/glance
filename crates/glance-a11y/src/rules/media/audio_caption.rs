//! audio-caption (deprecated, off by default): every `<audio>` has a captions track (WCAG
//! 1.2.1). Applies to every `<audio>`, rendered or not (one without `controls` has no box).
//! none: caption.

use super::CAPTION;
use crate::engine::rule::{CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "audio"))
}

pub const RULE: Rule = Rule {
    id: "audio-caption",
    applies,
    checks: &[CAPTION],
    after: None,
};
