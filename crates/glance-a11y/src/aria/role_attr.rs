//! Reading the `role` attribute (concepts-roles.md § The `role` attribute,
//! rules-aria-00-conventions.md § Role resolution): split on ASCII whitespace, compare
//! ASCII case-insensitively, and take the first concrete accepted role.

use super::role_info::{RoleKind, role_info};

/// What one token of a `role` value names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleToken {
    /// An accepted concrete role, by its canonical lower-case name.
    Concrete(&'static str),
    /// An abstract role, by its canonical lower-case name.
    Abstract(&'static str),
    /// Anything else, including `generic`, `doc-pageheader` and `doc-pagefooter`.
    Unknown,
}

pub fn classify_role_token(token: &str) -> RoleToken {
    match role_info(token) {
        Some(r) if r.kind == RoleKind::Concrete => RoleToken::Concrete(r.name),
        Some(r) if r.kind == RoleKind::Abstract => RoleToken::Abstract(r.name),
        _ => RoleToken::Unknown,
    }
}

/// The tokens of a `role` value (HTML ASCII whitespace: space, tab, LF, FF, CR).
pub fn role_tokens(value: &str) -> core::str::SplitAsciiWhitespace<'_> {
    value.split_ascii_whitespace()
}

/// The explicit role: the first token that is an accepted concrete role, skipping unknown
/// and abstract tokens; `None` when there is none (the implicit role then applies).
/// Presentational conflict resolution is separate ([`presentational_role_is_ignored`]).
pub fn explicit_role(value: &str) -> Option<&'static str> {
    role_tokens(value).find_map(|t| match classify_role_token(t) {
        RoleToken::Concrete(name) => Some(name),
        _ => None,
    })
}

/// The first token only, when it is an accepted concrete role. `aria-prohibited-attr` judges
/// `role="none button"` as `none`, and `aria-required-parent` does not accept a parent whose
/// first token is unknown (`role="foo list"`).
pub fn first_token_role(value: &str) -> Option<&'static str> {
    match classify_role_token(role_tokens(value).next()?) {
        RoleToken::Concrete(name) => Some(name),
        _ => None,
    }
}

/// `none` and `presentation`.
pub fn is_presentational_role(role: &str) -> bool {
    role.eq_ignore_ascii_case("none") || role.eq_ignore_ascii_case("presentation")
}

/// WAI-ARIA 1.2 §7.4 as observed: an explicit `none`/`presentation` is ignored (the implicit
/// role applies) when the element is focusable or carries any global ARIA attribute.
pub fn presentational_role_is_ignored(
    explicit: &str,
    is_focusable: bool,
    has_global_aria_attr: bool,
) -> bool {
    is_presentational_role(explicit) && (is_focusable || has_global_aria_attr)
}

/// The `aria-roledescription` check option `supportedRoles` default (spec-defined interface).
pub const DEFAULT_ROLEDESCRIPTION_SUPPORTED_ROLES: &[&str] = &[
    "button",
    "img",
    "checkbox",
    "radio",
    "combobox",
    "menuitemcheckbox",
    "menuitemradio",
];

/// How the `aria-roledescription` check treats the element's effective role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleDescriptionSupport {
    /// In `supportedRoles` (`image` counts as `img`): pass.
    Supported,
    /// Any other role: needs review.
    Review,
    /// No role, or `none`/`presentation`: fail. Callers pass `None` for a DPUB role on a
    /// `div` and for `generic`, which the check treats as no role.
    NoRole,
}

pub fn roledescription_support(
    role: Option<&str>,
    supported_roles: &[&str],
) -> RoleDescriptionSupport {
    let Some(role) = role.filter(|r| !is_presentational_role(r)) else {
        return RoleDescriptionSupport::NoRole;
    };
    let canonical = if role.eq_ignore_ascii_case("image") {
        "img"
    } else {
        role
    };
    if supported_roles
        .iter()
        .any(|r| r.eq_ignore_ascii_case(canonical))
    {
        RoleDescriptionSupport::Supported
    } else {
        RoleDescriptionSupport::Review
    }
}
