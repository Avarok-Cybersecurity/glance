//! server-side-image-map: a server-side image map (`<img ismap>`) needs review (WCAG 2.1.1):
//! its regions cannot be reached by keyboard. Applies to `<img ismap>` that assistive
//! technology can reach, with or without a link; `<input type=image ismap>` is not covered.
//! none: exists, which cannot tell, so every node is incomplete.

use crate::engine::rule::{Check, CheckError, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "img") && snap.attr(n, "ismap").is_some() && !is_hidden_for_at(page, n)?)
}

pub const RULE: Rule = Rule {
    id: "server-side-image-map",
    applies,
    checks: &[Check {
        id: "exists",
        evaluate: |_, _, _| Ok(CheckOutcome::bare(Tri::Undefined)),
    }],
    after: None,
};
