//! definition-list: `<dl>` holds only properly ordered `dt`/`dd` groups (WCAG 1.3.1). Applies
//! to `<dl>` without a role attribute that assistive technology can reach.
//! none: structured-dlitems, only-dlitems.
//! - only-dlitems: allowed children (offenders::allowed) have role `term`, `definition` or
//!   `listitem` (`dt`, `dd` and `li` natively; observed: `<dl><li>` passes), or are `script`,
//!   `template`, and `div` groups
//!   without a role, whose own children are judged the same way and reported as
//!   `div > <label>`.
//! - structured-dlitems: over the direct children only, rendered or not, fires when there
//!   are `dt` or `dd` children but no `dt` comes before the last `dd` (observed: `dt dd dt`
//!   and `dd dt dd` pass, `dd dt` fails). Data null.

use alloc::format;
use alloc::vec::Vec;

use super::offenders::{Offender, allowed, label_of, offenders, report};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_html(n, "dl") && snap.attr(n, "role").is_none() && !is_hidden_for_at(page, n)?)
}

const ROLES: &[&str] = &["term", "definition", "listitem"];
const TAGS: &[&str] = &["script", "template"];

fn is_group(page: &Page<'_>, c: NodeId) -> bool {
    let snap = page.snapshot();
    snap.is_html(c, "div") && snap.attr(c, "role").is_none()
}

fn only_dlitems(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let inner = |c: NodeId, _: &mut Vec<Offender>| allowed(page, c, TAGS, ROLES);
    let judge = |c: NodeId, out: &mut Vec<Offender>| -> Result<bool, CheckError> {
        if !is_group(page, c) {
            return allowed(page, c, TAGS, ROLES);
        }
        let prefix = label_of(page, c)?;
        for o in offenders(page, c, &inner)? {
            out.push(Offender {
                label: format!("{prefix} > {}", o.label),
                node: o.node,
            });
        }
        Ok(true)
    };
    Ok(report(offenders(page, n, &judge)?))
}

fn structured(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let snap = page.snapshot();
    let kids: Vec<NodeId> = snap.children(n).collect();
    let first_dt = kids.iter().position(|&c| snap.is_html(c, "dt"));
    let last_dd = kids.iter().rposition(|&c| snap.is_html(c, "dd"));
    let bad = match (first_dt, last_dd) {
        (None, None) => false,
        (Some(dt), Some(dd)) => dd < dt,
        _ => true,
    };
    Ok(CheckOutcome::bare(if bad { Tri::True } else { Tri::False }))
}

pub const RULE: Rule = Rule {
    id: "definition-list",
    applies,
    checks: &[
        Check {
            id: "structured-dlitems",
            evaluate: structured,
        },
        Check {
            id: "only-dlitems",
            evaluate: only_dlitems,
        },
    ],
    after: None,
};
