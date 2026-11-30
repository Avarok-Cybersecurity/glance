//! video-caption: every `<video>` that assistive technology can reach has captions (WCAG
//! 1.2.2). Without a captions track the node needs review; it never fails. none: caption.

use super::CAPTION;
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "video") && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "video-caption",
    applies,
    checks: &[CAPTION],
    after: None,
};
