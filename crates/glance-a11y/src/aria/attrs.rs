//! The ARIA attribute table: every known attribute, its value type, whether it is global and
//! whether it is deprecated (concepts-aria-tables.md, rules-aria-tables-values.md §1,
//! rules-aria-tables-roles.md §1). Attribute names are matched exactly (case-sensitive): an
//! attribute created as `aria-Label` is unknown (rules-aria-attrs-valid.md case 10).
//! `aria-colindextext` and `aria-rowindextext` (ARIA 1.3) are unknown: aria-valid-attr fails
//! them (differential case aria-valid-attr/16-indextext), which is also why every element
//! "accepts" them under aria-allowed-attr.

/// An attribute's value type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrValueType {
    /// `true` or `false`.
    Boolean,
    /// Exactly one token from the list (ASCII case-insensitive, untrimmed).
    Token(&'static [&'static str]),
    /// One or more whitespace-separated tokens from the list.
    Tokens(&'static [&'static str]),
    /// One id.
    IdRef,
    /// Whitespace-separated ids.
    IdRefs,
    /// Any string.
    String,
    /// A decimal number: optional sign, digits with an optional fraction, or `.digits`.
    Decimal,
    /// An integer (optional sign, digits) not below `min`.
    Int { min: i64 },
}

/// One row of the attribute table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrInfo {
    pub name: &'static str,
    pub value_type: AttrValueType,
    /// Accepted on every role, on unknown roles and on elements without a role.
    pub global: bool,
    pub deprecated: bool,
    /// An empty value is a plain pass rather than "needs review" (concepts-aria-tables.md).
    pub allow_empty: bool,
}

use AttrValueType::{Boolean, Decimal, IdRef, IdRefs, Int, String, Token, Tokens};

const TRISTATE: &[&str] = &["true", "false", "mixed", "undefined"];
const BOOL_UNDEFINED: &[&str] = &["true", "false", "undefined"];

const fn a(name: &'static str, value_type: AttrValueType) -> AttrInfo {
    let allow_empty = matches!(value_type, IdRef | IdRefs | String);
    AttrInfo {
        name,
        value_type,
        global: false,
        deprecated: false,
        allow_empty,
    }
}

const fn g(name: &'static str, value_type: AttrValueType) -> AttrInfo {
    AttrInfo {
        global: true,
        ..a(name, value_type)
    }
}

const fn empty_ok(info: AttrInfo) -> AttrInfo {
    AttrInfo {
        allow_empty: true,
        ..info
    }
}

const fn deprecated(info: AttrInfo) -> AttrInfo {
    AttrInfo {
        deprecated: true,
        ..info
    }
}

/// Every known attribute, sorted by name.
pub const ATTRS: &[AttrInfo] = &[
    g("aria-actions", IdRefs),
    a("aria-activedescendant", IdRef),
    g("aria-atomic", Boolean),
    a(
        "aria-autocomplete",
        Token(&["inline", "list", "both", "none"]),
    ),
    g("aria-braillelabel", String),
    g("aria-brailleroledescription", String),
    g("aria-busy", Boolean),
    a("aria-checked", Token(TRISTATE)),
    a("aria-colcount", Int { min: -1 }),
    a("aria-colindex", Int { min: 1 }),
    a("aria-colspan", Int { min: 1 }),
    g("aria-controls", IdRefs),
    empty_ok(g(
        "aria-current",
        Token(&["page", "step", "location", "date", "time", "true", "false"]),
    )),
    g("aria-describedby", IdRefs),
    g("aria-description", String),
    g("aria-details", IdRefs),
    g("aria-disabled", Boolean),
    deprecated(g(
        "aria-dropeffect",
        Tokens(&["copy", "execute", "link", "move", "none", "popup"]),
    )),
    g("aria-errormessage", IdRefs),
    a("aria-expanded", Token(BOOL_UNDEFINED)),
    g("aria-flowto", IdRefs),
    deprecated(g("aria-grabbed", Token(BOOL_UNDEFINED))),
    empty_ok(g(
        "aria-haspopup",
        Token(&["false", "true", "menu", "listbox", "tree", "grid", "dialog"]),
    )),
    g("aria-hidden", Token(BOOL_UNDEFINED)),
    g(
        "aria-invalid",
        Token(&["grammar", "false", "spelling", "true"]),
    ),
    g("aria-keyshortcuts", String),
    g("aria-label", String),
    g("aria-labelledby", IdRefs),
    a("aria-level", Int { min: 1 }),
    g("aria-live", Token(&["assertive", "off", "polite"])),
    a("aria-modal", Boolean),
    a("aria-multiline", Boolean),
    a("aria-multiselectable", Boolean),
    a(
        "aria-orientation",
        Token(&["horizontal", "vertical", "undefined"]),
    ),
    g("aria-owns", IdRefs),
    a("aria-placeholder", String),
    a("aria-posinset", Int { min: 1 }),
    a("aria-pressed", Token(TRISTATE)),
    a("aria-readonly", Boolean),
    g(
        "aria-relevant",
        Tokens(&["additions", "all", "removals", "text"]),
    ),
    a("aria-required", Boolean),
    g("aria-roledescription", String),
    a("aria-rowcount", Int { min: -1 }),
    a("aria-rowindex", Int { min: 1 }),
    a("aria-rowspan", Int { min: 0 }),
    a("aria-selected", Token(BOOL_UNDEFINED)),
    a("aria-setsize", Int { min: -1 }),
    a(
        "aria-sort",
        Token(&["ascending", "descending", "none", "other"]),
    ),
    a("aria-valuemax", Decimal),
    a("aria-valuemin", Decimal),
    a("aria-valuenow", Decimal),
    a("aria-valuetext", String),
];

/// The global attributes, in table order.
pub const GLOBAL_ATTRS: &[&str] = &{
    const N: usize = count_globals();
    let mut out = [""; N];
    let (mut i, mut j) = (0, 0);
    while i < ATTRS.len() {
        if ATTRS[i].global {
            out[j] = ATTRS[i].name;
            j += 1;
        }
        i += 1;
    }
    out
};

const fn count_globals() -> usize {
    let (mut i, mut n) = (0, 0);
    while i < ATTRS.len() {
        if ATTRS[i].global {
            n += 1;
        }
        i += 1;
    }
    n
}

/// The table row for an attribute name (exact, case-sensitive).
pub fn attr_info(name: &str) -> Option<&'static AttrInfo> {
    ATTRS
        .binary_search_by(|row| row.name.cmp(name))
        .ok()
        .map(|i| &ATTRS[i])
}

/// The attribute is in the known list (`aria-valid-attr`).
pub fn is_known_attr(name: &str) -> bool {
    attr_info(name).is_some()
}

pub fn is_global_attr(name: &str) -> bool {
    attr_info(name).is_some_and(|a| a.global)
}

/// `aria-grabbed` and `aria-dropeffect` (`aria-no-deprecated-attr`).
pub fn is_deprecated_attr(name: &str) -> bool {
    attr_info(name).is_some_and(|a| a.deprecated)
}

pub fn attr_value_type(name: &str) -> Option<AttrValueType> {
    attr_info(name).map(|a| a.value_type)
}
