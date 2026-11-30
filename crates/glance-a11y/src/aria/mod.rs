//! WAI-ARIA 1.2 and ARIA-in-HTML tables as the engine enforces them
//! (docs/spec/rules-aria-tables-*.md, concepts-aria-tables.md, concepts-roles.md), with the
//! autocomplete grammar. Pure data and pure functions of plain values: role names, attribute
//! names and values, tag names. Role names compare ASCII case-insensitively; attribute names
//! compare exactly.

mod allowed;
mod attrs;
mod autocomplete;
mod case_fallback;
mod elements;
mod implicit;
mod naming;
mod relations;
mod role_attr;
mod role_info;
mod roles_aria;
mod roles_ext;
mod values;

use core::cmp::Ordering;

pub use allowed::{AllowedRoles, allowed_roles};
pub use attrs::{
    ATTRS, AttrInfo, AttrValueType, GLOBAL_ATTRS, attr_info, attr_value_type, is_deprecated_attr,
    is_global_attr, is_known_attr,
};
pub use autocomplete::{
    ADDRESS_TYPE_TOKENS, AutocompleteOptions, AutocompleteOutcome, CONTACT_FIELD_NAMES,
    CONTACT_TOKENS, DEFAULT_IGNORED_VALUES, DEFAULT_STATE_TERMS, FIELD_NAMES, autocomplete_outcome,
};
pub use case_fallback::{CaseVerdict, case_sensitive_fallback, case_verdict};
pub use elements::{
    DEFAULT_ELEMENTS_ALLOWED_ARIA_LABEL, ElementAriaPolicy, element_allows_aria_attr,
    element_aria_policy, is_custom_element_name, is_naming_prohibited_element,
};
pub use implicit::{ImplicitRoleContext, implicit_role};
pub use naming::{is_naming_prohibited_foreign, is_naming_prohibited_html};
pub use relations::{RequiredAttr, RequiredWhen, required_attrs, required_context, required_owned};
pub use role_attr::{
    DEFAULT_ROLEDESCRIPTION_SUPPORTED_ROLES, RoleDescriptionSupport, RoleToken,
    classify_role_token, explicit_role, first_token_role, is_presentational_role,
    presentational_role_is_ignored, role_tokens, roledescription_support,
};
pub use role_info::{
    RoleInfo, RoleKind, RoleType, all_roles, has_presentational_children, is_abstract_role,
    is_attr_allowed_on_role, is_deprecated_role, is_landmark_role, is_name_from_content,
    is_naming_prohibited, is_valid_role, prohibited_attrs, role_info, role_type, supported_attrs,
};
pub use values::{AttrValueCheck, IdRefPolicy, ReviewKey, idref_policy, validate_attr_value};

/// Byte-wise comparison of two strings after ASCII lower-casing, the order the sorted tables
/// in this crate use for binary search.
pub fn cmp_ignore_ascii_case(a: &str, b: &str) -> Ordering {
    a.bytes()
        .map(|c| c.to_ascii_lowercase())
        .cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}
