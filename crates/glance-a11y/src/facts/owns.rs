//! ARIA ownership (docs/spec/rules-aria-context.md, "Ownership model"): the elements an element
//! owns through its flattened children and `aria-owns`, and the element that owns a node.
//! Hidden content is skipped; elements without a role of their own are transparent.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::at::is_hidden_for_at;
use super::focus::is_focusable;
use super::ids::idrefs;
use super::roles::{has_global_aria_attr, role};
use crate::aria::{first_token_role, is_presentational_role};
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Roles that do not stop the ownership walk (as no role at all).
const TRANSPARENT_ROLES: [&str; 4] = ["generic", "none", "presentation", "paragraph"];

/// The role a `role` value names when it is a single concrete token (ASCII case-insensitive):
/// the context rules ignore fallback lists (aria-required-children/30, aria-required-parent/27).
pub fn single_role(value: &str) -> Option<&'static str> {
    let mut tokens = value.split_ascii_whitespace();
    let first = tokens.next()?;
    tokens
        .next()
        .is_none()
        .then(|| first_token_role(first))
        .flatten()
}

/// The role the walk sees: a `role` attribute counts only as a single concrete token, so an
/// unknown, abstract or fallback-list value leaves the element without a role (it is passed
/// through: aria-required-children/30, 31); otherwise the resolved role. `None` for an
/// element the walk passes through.
pub fn owned_role(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, HostError> {
    let r = match page.snapshot().attr(n, "role") {
        Some(v) if v.trim().is_empty() || is_presentational_first(v) => role(page, n)?,
        Some(v) => single_role(v),
        None => role(page, n)?,
    };
    Ok(r.filter(|r| !TRANSPARENT_ROLES.contains(r)))
}

/// The first token is `none`/`presentation`, which role resolution handles.
pub fn is_presentational_first(v: &str) -> bool {
    v.split_ascii_whitespace()
        .next()
        .is_some_and(is_presentational_role)
}

/// The element stops the walk: it has a role, is focusable, or has a global ARIA attribute.
pub fn is_owned_element(page: &Page<'_>, n: NodeId) -> Result<bool, HostError> {
    Ok(owned_role(page, n)?.is_some() || is_focusable(page, n)? || has_global_aria_attr(page, n))
}

/// The visible elements `n` owns, in tree order and then `aria-owns` order.
pub fn owned_elements(page: &Page<'_>, n: NodeId) -> Result<Vec<NodeId>, HostError> {
    let mut out = Vec::new();
    for c in page.snapshot().children(n) {
        walk(page, c, &mut out)?;
    }
    for o in idrefs(page, n, "aria-owns") {
        walk(page, o, &mut out)?;
    }
    Ok(out)
}

fn walk(page: &Page<'_>, n: NodeId, out: &mut Vec<NodeId>) -> Result<(), HostError> {
    let snap = page.snapshot();
    if !snap.is_element(n) || is_hidden_for_at(page, n)? {
        return Ok(());
    }
    if is_owned_element(page, n)? {
        out.push(n);
        return Ok(());
    }
    for c in snap.children(n) {
        walk(page, c, out)?;
    }
    Ok(())
}

/// The element whose `aria-owns` lists `n` (the first in tree order), else `n`'s flattened
/// parent.
pub fn owner(page: &Page<'_>, n: NodeId) -> Option<NodeId> {
    let index = page.facts().owners.get_or_init(|| {
        let mut map = BTreeMap::new();
        for e in page.snapshot().nodes() {
            for o in idrefs(page, e, "aria-owns") {
                map.entry(o).or_insert(e);
            }
        }
        map
    });
    index.get(&n).copied().or_else(|| page.snapshot().parent(n))
}
