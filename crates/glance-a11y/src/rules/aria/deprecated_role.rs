//! aria-deprecated-role: the explicit role (first known concrete token) is not deprecated:
//! `directory`, `doc-biblioentry`, `doc-endnote` (rules-aria-roles.md).
//! none: deprecatedrole.

use serde_json::json;

use super::roles::has_role_tokens_and_visible;
use crate::aria::is_deprecated_role;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::roles::explicit_role;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Fails (in `none`) with the deprecated role's lower-case name as a string.
fn evaluate(page: &Page<'_>, n: NodeId, _: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    Ok(
        match explicit_role(page, n).filter(|r| is_deprecated_role(r)) {
            Some(r) => CheckOutcome::with_data(Tri::True, json!(r)),
            None => CheckOutcome::bare(Tri::False),
        },
    )
}

pub const RULE: Rule = Rule {
    id: "aria-deprecated-role",
    applies: has_role_tokens_and_visible,
    checks: &[Check {
        id: "deprecatedrole",
        evaluate,
    }],
    after: None,
};
