//! nested-interactive: an element whose role makes its children presentational holds no
//! focusable widget (WCAG 4.1.2). Selects rendered elements assistive technology can reach
//! whose role (see `own_role`) has presentational children. Check `no-focusable-content` (any):
//! fails when a flattened-tree descendant is focusable and has a widget or composite role (an
//! offender's own content is not searched). When some offenders have a negative `tabindex`,
//! only those are the related nodes and the data is `{"messageKey": "notHidden"}`; otherwise
//! every offender is related and the data is null.

use alloc::vec::Vec;

use serde_json::{Value, json};

use crate::aria::{RoleType, has_presentational_children, role_tokens};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::focus::{is_focusable, tabindex};
use crate::facts::roles::{get_role_type, implicit_role, role};
use crate::page::Page;
use crate::snapshot::NodeId;

/// The role this rule reads: a `role` attribute of several tokens gives no explicit role, a
/// DPUB role is ignored for the native one (`<img role=doc-noteref>` applies,
/// `<div role=doc-pagebreak>` does not), and a `summary` is a button wherever it is (all
/// observed: cases 50-61).
fn own_role(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, CheckError> {
    let snap = page.snapshot();
    let tokens = snap.attr(n, "role").map_or(0, |v| role_tokens(v).count());
    let dpub = snap
        .attr(n, "role")
        .is_some_and(|v| v.trim().to_ascii_lowercase().starts_with("doc-"));
    if tokens == 1 && !dpub {
        return Ok(role(page, n)?);
    }
    if snap.is_html(n, "summary") {
        return Ok(Some("button"));
    }
    Ok(if tokens == 0 && !dpub {
        role(page, n)?
    } else {
        implicit_role(page, n)?
    })
}

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(own_role(page, n)?.is_some_and(has_presentational_children) && !is_hidden_for_at(page, n)?)
}

/// Focusable widget descendants, in tree order; an offender's own content is not searched.
fn offenders(page: &Page<'_>, n: NodeId, out: &mut Vec<NodeId>) -> Result<(), CheckError> {
    for c in page.snapshot().children(n) {
        let widget = matches!(
            get_role_type(page, c)?,
            Some(RoleType::Widget | RoleType::Composite)
        );
        if widget && is_focusable(page, c)? {
            out.push(c);
        } else {
            offenders(page, c, out)?;
        }
    }
    Ok(())
}

fn no_focusable_content(
    page: &Page<'_>,
    n: NodeId,
    _: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let mut found = Vec::new();
    offenders(page, n, &mut found)?;
    if found.is_empty() {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let untabbable: Vec<NodeId> = found
        .iter()
        .copied()
        .filter(|&c| tabindex(page, c).is_some_and(|t| t < 0))
        .collect();
    let (data, related) = if untabbable.is_empty() {
        (Value::Null, found)
    } else {
        (json!({ "messageKey": "notHidden" }), untabbable)
    };
    Ok(CheckOutcome {
        result: Tri::False,
        data,
        related,
    })
}

pub const RULE: Rule = Rule {
    id: "nested-interactive",
    applies,
    checks: &[Check {
        id: "no-focusable-content",
        evaluate: no_focusable_content,
    }],
    after: None,
};
