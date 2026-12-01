//! Roles (docs/spec/concepts-roles.md): the explicit role from the `role` attribute, the
//! implicit role from `aria::implicit_role`, presentational conflict resolution (WAI-ARIA 1.2
//! §7.4 as observed) and inherited presentation of required owned elements.

use super::cache::memo;
use super::focus::is_focusable;
use super::role_context::PageRoleContext;
use crate::aria::{self, RoleType, is_presentational_role, role_tokens};
use crate::generated::snapshot_columns::{NS_HTML, NS_MATHML};
use crate::host::HostError;
use crate::page::Page;
use crate::snapshot::NodeId;

/// The first usable token of the `role` attribute (trimmed, case-insensitive, fallback list);
/// `None` without one. Conflict resolution is not applied.
pub fn explicit_role(page: &Page<'_>, n: NodeId) -> Option<&'static str> {
    page.snapshot()
        .attr(n, "role")
        .and_then(aria::explicit_role)
}

/// The role the element's exposed ElementInternals give it: their `role` read as a `role`
/// attribute would be (integration-fixtures.md §6(a)).
pub fn internal_role(page: &Page<'_>, n: NodeId) -> Option<&'static str> {
    page.snapshot()
        .internal(n, "role")
        .and_then(aria::explicit_role)
}

/// The implicit role: the native role of an HTML element, `math` for a MathML `<math>` root
/// (observed: conformance/cases/aria-prohibited-attr/91-svg-mathml.html, nested-interactive),
/// else the role its exposed internals give it (concepts-roles.md, effective role step 3);
/// `None` when neither gives one.
pub fn implicit_role(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, HostError> {
    let snap = page.snapshot();
    if !snap.is_element(n) {
        return Ok(None);
    }
    if snap.namespace(n) == NS_MATHML && snap.tag(n) == "math" {
        return Ok(Some("math"));
    }
    let native = if snap.namespace(n) == NS_HTML {
        aria::implicit_role(snap.tag(n), &PageRoleContext::new(page, n)?)
    } else {
        None
    };
    Ok(native.or_else(|| internal_role(page, n)))
}

/// The element carries a global ARIA attribute (any value, empty included).
pub fn has_global_aria_attr(page: &Page<'_>, n: NodeId) -> bool {
    page.snapshot()
        .attrs(n)
        .any(|(name, _)| aria::is_global_attr(name))
}

/// Why a presentational role was not honoured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentationConflict {
    /// The element carries a global ARIA attribute.
    GlobalAria,
    /// The element is focusable.
    Focusable,
    /// Both.
    Both,
}

/// The conflict that makes a `none`/`presentation` role be ignored, if any (WAI-ARIA 1.2 §7.4).
pub fn presentation_conflict(
    page: &Page<'_>,
    n: NodeId,
) -> Result<Option<PresentationConflict>, HostError> {
    Ok(
        match (has_global_aria_attr(page, n), is_focusable(page, n)?) {
            (true, true) => Some(PresentationConflict::Both),
            (true, false) => Some(PresentationConflict::GlobalAria),
            (false, true) => Some(PresentationConflict::Focusable),
            (false, false) => None,
        },
    )
}

/// The presentational role the element declares before conflict resolution: an explicit
/// `none`/`presentation`, one inherited from its owner, or the implicit `presentation` of
/// `<img alt="">`.
pub fn declared_presentation(
    page: &Page<'_>,
    n: NodeId,
) -> Result<Option<&'static str>, HostError> {
    if let Some(r) = explicit_role(page, n) {
        return Ok(is_presentational_role(r).then_some(r));
    }
    if let Some(r) = inherited_presentation(page, n)? {
        return Ok(Some(r));
    }
    Ok(implicit_role(page, n)?.filter(|r| is_presentational_role(r)))
}

/// The effective role: explicit, else inherited presentation, else implicit, with a
/// presentational role replaced by the implicit role when a conflict applies.
pub fn role(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, HostError> {
    memo(&page.facts().role[n.idx()], || {
        if !page.snapshot().is_element(n) {
            return Ok(None);
        }
        let explicit = explicit_role(page, n);
        if explicit.is_some_and(|r| !is_presentational_role(r)) {
            return Ok(explicit);
        }
        let implicit = implicit_role(page, n)?;
        match declared_presentation(page, n)? {
            Some(p) if presentation_conflict(page, n)?.is_none() => Ok(Some(p)),
            // An overridden implicit `presentation` (`<img alt="">`) resolves to `img`.
            Some(_) if implicit.is_some_and(is_presentational_role) => Ok(Some("img")),
            _ => Ok(implicit),
        }
    })
    .copied()
}

/// `getRoleType` of the effective role.
pub fn get_role_type(page: &Page<'_>, n: NodeId) -> Result<Option<RoleType>, HostError> {
    Ok(role(page, n)?.and_then(aria::role_type))
}

/// Required owned elements inherit their owner's presentational role (`<ul role=none><li>`,
/// `<table role=presentation><tr><td>`), unless they have an explicit role.
fn inherited_presentation(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, HostError> {
    let snap = page.snapshot();
    let owners: &[&str] = match snap.tag(n) {
        _ if snap.namespace(n) != NS_HTML => return Ok(None),
        "li" => &["ul", "ol", "menu"],
        "td" | "th" => &["tr"],
        "tr" => &["table", "thead", "tbody", "tfoot"],
        "thead" | "tbody" | "tfoot" | "caption" => &["table"],
        _ => return Ok(None),
    };
    let Some(owner) = snap
        .dom_parent(n)
        .filter(|&p| owners.iter().any(|t| snap.is_html(p, t)))
    else {
        return Ok(None);
    };
    Ok(role(page, owner)?.filter(|r| is_presentational_role(r)))
}

/// A role attribute whose first token is a DPUB role (`doc-…`, any case). Rules that read the
/// role table directly ignore it for the native role (observed in nested-interactive and list).
pub fn starts_with_dpub_role(value: &str) -> bool {
    value
        .trim_start()
        .get(..4)
        .is_some_and(|p| p.eq_ignore_ascii_case("doc-"))
}

/// The element's own role as rules that read the role table directly see it: a `role`
/// attribute of several tokens gives no explicit role, a DPUB role is ignored for the native
/// one (`<img role=doc-noteref>` is an image, `<div role=doc-pagebreak>` has none), and a
/// `summary` is a button wherever it is (all observed: nested-interactive cases 50-61,
/// link-name cases 50-72).
pub fn own_role(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, HostError> {
    let snap = page.snapshot();
    let tokens = snap.attr(n, "role").map_or(0, |v| role_tokens(v).count());
    let dpub = snap.attr(n, "role").is_some_and(starts_with_dpub_role);
    if tokens == 1 && !dpub {
        return role(page, n);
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
