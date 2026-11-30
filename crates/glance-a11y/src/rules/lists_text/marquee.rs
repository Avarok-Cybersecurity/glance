//! marquee: the `<marquee>` element is not used (WCAG 2.2.2). Applies to every HTML
//! `<marquee>`, hidden or not; `none: [is-on-screen]` fires when it is visible on screen. An
//! empty marquee has no box and passes. `aria-hidden` does not matter. Data null.

use super::blink::IS_ON_SCREEN;
use crate::engine::rule::{CheckError, Rule};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_html(n, "marquee"))
}

pub const RULE: Rule = Rule {
    id: "marquee",
    applies,
    checks: &[IS_ON_SCREEN],
    after: None,
};
