//! aria-roles: every `role` value names at least one known role, and no token names an
//! abstract role (rules-aria-roles.md). Tokens split on ASCII whitespace and compare ASCII
//! case-insensitively, except that only a lower-case abstract name is reported abstract;
//! data keeps their original case.
//! none: invalidrole, abstractrole, unsupportedrole.

use alloc::vec::Vec;
use serde_json::json;

use crate::aria::{RoleToken, classify_role_token, role_tokens};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::page::Page;
use crate::snapshot::NodeId;

fn tokens<'a>(page: &Page<'a>, n: NodeId) -> Vec<&'a str> {
    page.snapshot()
        .attr(n, "role")
        .map_or_else(Vec::new, |v| role_tokens(v).collect())
}

/// An element whose `role` holds at least one token, visible to assistive technology.
pub fn has_role_tokens_and_visible(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    Ok(page.snapshot().is_element(n) && !tokens(page, n).is_empty() && !is_hidden_for_at(page, n)?)
}

/// `true` (fails, in `none`) with the tokens as data when there are any.
fn report(found: Vec<&str>) -> CheckOutcome {
    if found.is_empty() {
        CheckOutcome::bare(Tri::False)
    } else {
        CheckOutcome::with_data(Tri::True, json!(found))
    }
}

fn invalid(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let all = tokens(page, n);
    let unknown = all
        .iter()
        .all(|t| classify_role_token(t) == RoleToken::Unknown);
    Ok(report(if unknown { all } else { Vec::new() }))
}

fn abstract_role(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let found = tokens(page, n)
        .into_iter()
        // Exact match: `role=WIDGET` passes (case 12), although lookups ignore case.
        .filter(|t| matches!(classify_role_token(t), RoleToken::Abstract(name) if name == *t))
        .collect();
    Ok(report(found))
}

pub const RULE: Rule = Rule {
    id: "aria-roles",
    applies: has_role_tokens_and_visible,
    checks: &[
        Check {
            id: "invalidrole",
            evaluate: invalid,
        },
        Check {
            id: "abstractrole",
            evaluate: abstract_role,
        },
        // No role is marked unsupported in the standards data, so this never fires.
        Check {
            id: "unsupportedrole",
            evaluate: |_, _, _| Ok(CheckOutcome::bare(Tri::False)),
        },
    ],
    after: None,
};
