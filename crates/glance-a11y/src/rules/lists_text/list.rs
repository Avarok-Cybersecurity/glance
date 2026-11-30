//! list: `<ul>` and `<ol>` hold only list items (WCAG 1.3.1). Applies to lists that keep their
//! native role (no explicit role) and that assistive technology can reach.
//! none: only-listitems. Allowed children (offenders::allowed): role `listitem` (`<li>`
//! natively), `<script>`, `<template>`; children that are not rendered are
//! skipped; `aria-hidden` does not excuse a child.

use super::offenders::{allowed, offenders, report};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok((snap.is_html(n, "ul") || snap.is_html(n, "ol"))
        && snap.attr(n, "role").is_none()
        && !is_hidden_for_at(page, n)?)
}

fn only_listitems(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let judge = |c: NodeId, _: &mut alloc::vec::Vec<_>| {
        allowed(page, c, &["script", "template"], &["listitem"])
    };
    Ok(report(offenders(page, n, &judge)?))
}

pub const RULE: Rule = Rule {
    id: "list",
    applies,
    checks: &[Check {
        id: "only-listitems",
        evaluate: only_listitems,
    }],
    after: None,
};
