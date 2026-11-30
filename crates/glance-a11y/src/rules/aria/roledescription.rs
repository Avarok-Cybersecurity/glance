//! aria-roledescription (deprecated, disabled by default): `aria-roledescription` is used only
//! on roles that support it (rules-aria-roles.md). Supported roles pass, other roles need
//! review, elements without a role (generic, presentational, DPUB on a div) fail.
//! any: aria-roledescription.

use alloc::vec::Vec;
use serde_json::Value;

use crate::aria::{RoleDescriptionSupport, roledescription_support};
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::at::is_hidden_for_at;
use crate::facts::roles::{implicit_role, role};
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    Ok(snap.is_element(n)
        && snap.attr(n, "aria-roledescription").is_some()
        && !is_hidden_for_at(page, n)?)
}

/// The `supportedRoles` option.
fn supported_roles(o: &CheckOptions) -> Result<Vec<&str>, CheckError> {
    let bad = || CheckError::bad_options("aria-roledescription", "expected supportedRoles");
    o.get("supportedRoles")
        .and_then(Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(|v| v.as_str().ok_or_else(bad))
        .collect()
}

fn evaluate(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    let supported = supported_roles(o)?;
    // A DPUB role counts as the element's native role (cases 11: a div fails, a named section
    // is reviewed as a region).
    let r = match role(page, n)? {
        Some(r) if r.starts_with("doc-") => implicit_role(page, n)?,
        r => r,
    };
    Ok(CheckOutcome::bare(
        match roledescription_support(r, &supported) {
            RoleDescriptionSupport::Supported => Tri::True,
            RoleDescriptionSupport::Review => Tri::Undefined,
            RoleDescriptionSupport::NoRole => Tri::False,
        },
    ))
}

pub const RULE: Rule = Rule {
    id: "aria-roledescription",
    applies,
    checks: &[Check {
        id: "aria-roledescription",
        evaluate,
    }],
    after: None,
};
