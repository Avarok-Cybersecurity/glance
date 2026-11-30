//! dlitem: every `<dt>` and `<dd>` is inside a definition list (WCAG 1.3.1). Applies to `dt`
//! and `dd` without a role attribute that assistive technology can reach. any: dlitem, which
//! passes when the flattened parent is a `<dl>`, or a `<div>` (no role, or a presentational
//! role) whose parent is a `<dl>`. The `<dl>` may have no role, `list`, `none` or
//! `presentation` (as observed); any other role fails. Data null.

use crate::aria::is_presentational_role;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::roles::explicit_role;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok((snap.is_html(n, "dt") || snap.is_html(n, "dd"))
        && snap.attr(n, "role").is_none()
        && !is_hidden_for_at(page, n)?)
}

fn is_dl(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot().is_html(n, "dl")
        && explicit_role(page, n).is_none_or(|r| r == "list" || is_presentational_role(r))
}

fn dlitem(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let parent = snap.parent(n);
    let grouped = |p: NodeId| {
        snap.is_html(p, "div")
            && explicit_role(page, p).is_none_or(is_presentational_role)
            && snap.parent(p).is_some_and(|g| is_dl(page, g))
    };
    let ok = parent.is_some_and(|p| is_dl(page, p) || grouped(p));
    Ok(CheckOutcome::bare(if ok { Tri::True } else { Tri::False }))
}

pub const RULE: Rule = Rule {
    id: "dlitem",
    applies,
    checks: &[Check {
        id: "dlitem",
        evaluate: dlitem,
    }],
    after: None,
};
