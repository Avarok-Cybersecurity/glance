//! blink: the `<blink>` element is not used (WCAG 2.2.2). Applies to every HTML `<blink>`,
//! hidden or not; `none: [is-on-screen]` fires when the element is visible on screen
//! (docs/spec/concepts-visibility.md section 3). `aria-hidden` does not matter. Data null.

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::visibility::is_visible_on_screen;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "blink"))
}

fn is_on_screen(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let on = is_visible_on_screen(page, n)?;
    Ok(CheckOutcome::bare(if on { Tri::True } else { Tri::False }))
}

/// Shared with marquee.
pub const IS_ON_SCREEN: Check = Check {
    id: "is-on-screen",
    evaluate: is_on_screen,
};

pub const RULE: Rule = Rule {
    id: "blink",
    applies,
    checks: &[IS_ON_SCREEN],
    after: None,
};
