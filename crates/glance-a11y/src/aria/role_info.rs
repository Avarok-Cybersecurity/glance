//! The role row type and lookups over the role tables in `roles_aria` and `roles_ext`.

use super::cmp_ignore_ascii_case;
use super::{roles_aria, roles_ext};

/// How the role table classifies a role name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleKind {
    /// Usable as an author role.
    Concrete,
    /// An abstract WAI-ARIA role: known, never usable.
    Abstract,
    /// Defined by a standard but rejected as an author role (`generic`, `doc-pageheader`,
    /// `doc-pagefooter`): reported invalid by `aria-roles`.
    Rejected,
}

/// The category `commons.aria.getRoleType` reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleType {
    Widget,
    Composite,
    Structure,
    Landmark,
    Window,
    Abstract,
    /// The DPUB link roles report their superclass name, `link` (concepts-roles.md).
    Link,
}

impl RoleType {
    pub fn as_str(self) -> &'static str {
        match self {
            RoleType::Widget => "widget",
            RoleType::Composite => "composite",
            RoleType::Structure => "structure",
            RoleType::Landmark => "landmark",
            RoleType::Window => "window",
            RoleType::Abstract => "abstract",
            RoleType::Link => "link",
        }
    }
}

pub(crate) const NFC: u8 = 1;
pub(crate) const PRES: u8 = 2;
pub(crate) const NP: u8 = 4;
pub(crate) const DEPR: u8 = 8;

/// One row of the role tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoleInfo {
    /// Lower-case canonical name.
    pub name: &'static str,
    pub kind: RoleKind,
    pub role_type: RoleType,
    /// Attributes supported beyond the globals (rules-aria-tables-roles.md §1).
    pub supported_attrs: &'static [&'static str],
    pub(crate) flags: u8,
}

impl RoleInfo {
    /// Name computed from content (concepts-aria-tables.md, including the deviations).
    pub fn name_from_content(&self) -> bool {
        self.flags & NFC != 0
    }
    /// Children presentational.
    pub fn presentational_children(&self) -> bool {
        self.flags & PRES != 0
    }
    /// `aria-label`/`aria-labelledby` prohibited.
    pub fn naming_prohibited(&self) -> bool {
        self.flags & NP != 0
    }
    pub fn deprecated(&self) -> bool {
        self.flags & DEPR != 0
    }
}

pub(crate) const fn row(
    name: &'static str,
    role_type: RoleType,
    flags: u8,
    supported_attrs: &'static [&'static str],
) -> RoleInfo {
    RoleInfo {
        name,
        kind: RoleKind::Concrete,
        role_type,
        supported_attrs,
        flags,
    }
}

/// The table row for a role name, ASCII case-insensitive. Includes abstract and rejected
/// roles; use [`is_valid_role`] for "usable as an author role".
pub fn role_info(name: &str) -> Option<&'static RoleInfo> {
    [roles_aria::ROLES, roles_ext::ROLES]
        .into_iter()
        .find_map(|table| {
            table
                .binary_search_by(|r| cmp_ignore_ascii_case(r.name, name))
                .ok()
                .map(|i| &table[i])
        })
}

/// Every row of the role tables: WAI-ARIA, then DPUB-ARIA, Graphics ARIA and the rest.
pub fn all_roles() -> impl Iterator<Item = &'static RoleInfo> {
    roles_aria::ROLES.iter().chain(roles_ext::ROLES.iter())
}

fn concrete(name: &str) -> Option<&'static RoleInfo> {
    role_info(name).filter(|r| r.kind == RoleKind::Concrete)
}

/// A concrete role the engine accepts (`isValidRole`).
pub fn is_valid_role(name: &str) -> bool {
    concrete(name).is_some()
}

pub fn is_abstract_role(name: &str) -> bool {
    role_info(name).is_some_and(|r| r.kind == RoleKind::Abstract)
}

/// `directory`, `doc-biblioentry`, `doc-endnote`.
pub fn is_deprecated_role(name: &str) -> bool {
    concrete(name).is_some_and(|r| r.deprecated())
}

/// `getRoleType`: `None` for unknown and rejected roles.
pub fn role_type(name: &str) -> Option<RoleType> {
    role_info(name)
        .filter(|r| r.kind != RoleKind::Rejected)
        .map(|r| r.role_type)
}

/// Attributes the role supports beyond the globals; empty for unknown roles.
pub fn supported_attrs(role: &str) -> &'static [&'static str] {
    concrete(role).map_or(&[], |r| r.supported_attrs)
}

/// The attribute is global, or supported by `role` (`None`: no role, globals only).
pub fn is_attr_allowed_on_role(role: Option<&str>, attr: &str) -> bool {
    super::is_global_attr(attr) || role.is_some_and(|r| supported_attrs(r).contains(&attr))
}

pub fn is_name_from_content(role: &str) -> bool {
    role_info(role).is_some_and(RoleInfo::name_from_content)
}

pub fn has_presentational_children(role: &str) -> bool {
    role_info(role).is_some_and(RoleInfo::presentational_children)
}

pub fn is_naming_prohibited(role: &str) -> bool {
    role_info(role).is_some_and(RoleInfo::naming_prohibited)
}

/// The attributes `aria-prohibited-attr` reports for the role, in report order.
pub fn prohibited_attrs(role: &str) -> &'static [&'static str] {
    if is_naming_prohibited(role) {
        &["aria-label", "aria-labelledby"]
    } else {
        &[]
    }
}

/// Roles that are landmarks (DPUB landmark roles included).
pub fn is_landmark_role(role: &str) -> bool {
    concrete(role).is_some_and(|r| r.role_type == RoleType::Landmark)
}
