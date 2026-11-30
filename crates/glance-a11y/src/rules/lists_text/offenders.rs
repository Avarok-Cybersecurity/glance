//! Shared by `only-listitems` and `only-dlitems`: the rendered children of a list that are not
//! allowed there, and the `{"values": ...}` outcome that reports them.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::json;

use crate::aria::{first_token_role, is_presentational_role};
use crate::engine::rule::{CheckError, CheckOutcome, Tri};
use crate::facts::roles::{implicit_role, presentation_conflict, starts_with_dpub_role};
use crate::facts::visibility::is_hidden_for_everyone;
use crate::page::Page;
use crate::snapshot::NodeId;

/// A child that is not allowed: its label (`tag`, `[role=x]`, `#text`, or `parent > label`)
/// and the element (text has none).
pub struct Offender {
    pub label: String,
    pub node: Option<NodeId>,
}

/// The role the list checks judge a child by: the first token of its role attribute when that
/// is a known role (no fallback to later tokens), with a presentational role that does not
/// apply (focusable, or a global ARIA attribute) replaced by the implicit role; the implicit
/// role without a role attribute.
pub fn child_role(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, CheckError> {
    let Some(attr) = page.snapshot().attr(n, "role") else {
        return Ok(implicit_role(page, n)?);
    };
    match first_token_role(attr) {
        Some(r) if is_presentational_role(r) && presentation_conflict(page, n)?.is_some() => {
            Ok(implicit_role(page, n)?)
        }
        other => Ok(other),
    }
}

/// A child is allowed when its role attribute names an allowed role first, or, without a role
/// attribute (or one starting with a DPUB role), when its tag or its implicit role is allowed
/// (observed: `<li role=doc-biblioentry>` is allowed in a list; `<li role=none
/// tabindex=0>` is not allowed, although its role resolves to `listitem`).
pub fn allowed(
    page: &Page<'_>,
    n: NodeId,
    tags: &[&str],
    roles: &[&str],
) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let Some(attr) = snap.attr(n, "role").filter(|v| !starts_with_dpub_role(v)) else {
        let implicit = implicit_role(page, n)?;
        return Ok(
            tags.iter().any(|t| snap.is_html(n, t)) || implicit.is_some_and(|r| roles.contains(&r))
        );
    };
    Ok(first_token_role(attr).is_some_and(|r| roles.contains(&r)))
}

/// How an offending element is written: `[role=<role>]` when the first token of its role
/// attribute is a known role ([`child_role`] then names it), else its tag name (observed:
/// `role="foo button"` is written as the tag, `<li role=none tabindex=0>` as `[role=listitem]`).
pub fn label_of(page: &Page<'_>, n: NodeId) -> Result<String, CheckError> {
    let snap = page.snapshot();
    let known = snap.attr(n, "role").and_then(first_token_role).is_some();
    Ok(match child_role(page, n)?.filter(|_| known) {
        Some(r) => alloc::format!("[role={r}]"),
        None => String::from(snap.tag(n)),
    })
}

/// Judges one rendered element child: true when it is allowed (or reported itself).
pub type Judge<'a> = dyn Fn(NodeId, &mut Vec<Offender>) -> Result<bool, CheckError> + 'a;

/// The offending flattened children of `parent`: non-blank text, and elements that are
/// rendered and that `judge` does not accept. `judge` may report nested offenders itself (a
/// definition-list group) by pushing them and returning true.
pub fn offenders(
    page: &Page<'_>,
    parent: NodeId,
    judge: &Judge<'_>,
) -> Result<Vec<Offender>, CheckError> {
    let snap = page.snapshot();
    let mut out = Vec::new();
    for c in snap.children(parent) {
        if !snap.is_element(c) {
            if !snap.text(c).trim().is_empty() {
                out.push(Offender {
                    label: String::from("#text"),
                    node: None,
                });
            }
            continue;
        }
        if is_hidden_for_everyone(page, c)? || judge(c, &mut out)? {
            continue;
        }
        out.push(Offender {
            label: label_of(page, c)?,
            node: Some(c),
        });
    }
    Ok(out)
}

/// (none) Fires when there are offenders: data `{"values": "<distinct labels, in order>"}`,
/// related nodes every offending element.
pub fn report(found: Vec<Offender>) -> CheckOutcome {
    if found.is_empty() {
        return CheckOutcome::bare(Tri::False);
    }
    let mut labels: Vec<&str> = Vec::new();
    for o in &found {
        if !labels.contains(&o.label.as_str()) {
            labels.push(&o.label);
        }
    }
    let values = labels.join(", ");
    CheckOutcome {
        result: Tri::True,
        data: json!({ "values": values }),
        related: found.iter().filter_map(|o| o.node).collect(),
    }
}
