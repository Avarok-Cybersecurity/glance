//! Required attributes, required context and required owned elements per role
//! (rules-aria-tables-roles.md §2, rules-aria-tables-values.md §2). List order is the order the
//! rules report in `data`.

use super::cmp_ignore_ascii_case;

/// When a required attribute is required.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequiredWhen {
    Always,
    /// Only while `aria-expanded="true"` (combobox `aria-controls`).
    Expanded,
    /// Only when the element is focusable (separator `aria-valuenow`).
    Focusable,
}

/// One required attribute. Native elements may supply it implicitly (a native checkbox with
/// `role=switch` supplies `aria-checked`); that is the engine's decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequiredAttr {
    pub name: &'static str,
    pub when: RequiredWhen,
}

const fn always(name: &'static str) -> RequiredAttr {
    RequiredAttr {
        name,
        when: RequiredWhen::Always,
    }
}

const CHECKED: &[RequiredAttr] = &[always("aria-checked")];
const VALUENOW: &[RequiredAttr] = &[always("aria-valuenow")];

/// Sorted by role.
const REQUIRED_ATTRS: &[(&str, &[RequiredAttr])] = &[
    ("checkbox", CHECKED),
    (
        "combobox",
        &[
            always("aria-expanded"),
            RequiredAttr {
                name: "aria-controls",
                when: RequiredWhen::Expanded,
            },
        ],
    ),
    ("heading", &[always("aria-level")]),
    ("menuitemcheckbox", CHECKED),
    ("menuitemradio", CHECKED),
    ("meter", VALUENOW),
    ("radio", CHECKED),
    ("scrollbar", VALUENOW),
    (
        "separator",
        &[RequiredAttr {
            name: "aria-valuenow",
            when: RequiredWhen::Focusable,
        }],
    ),
    ("slider", VALUENOW),
    ("switch", CHECKED),
];

const CELL_CONTEXT: &[&str] = &["row"];
const MENU_ITEM_CONTEXT: &[&str] = &["menu", "menubar", "group"];

/// Sorted by role.
const REQUIRED_CONTEXT: &[(&str, &[&str])] = &[
    ("caption", &["figure", "table", "grid", "treegrid"]),
    ("cell", CELL_CONTEXT),
    ("columnheader", CELL_CONTEXT),
    ("gridcell", CELL_CONTEXT),
    ("listitem", &["list"]),
    ("menuitem", MENU_ITEM_CONTEXT),
    ("menuitemcheckbox", MENU_ITEM_CONTEXT),
    ("menuitemradio", MENU_ITEM_CONTEXT),
    ("option", &["group", "listbox"]),
    ("row", &["grid", "rowgroup", "table", "treegrid"]),
    ("rowgroup", &["grid", "table", "treegrid"]),
    ("rowheader", CELL_CONTEXT),
    ("tab", &["tablist"]),
    ("treeitem", &["group", "tree"]),
];

const TABLE_OWNED: &[&str] = &["rowgroup", "row"];
const MENU_OWNED: &[&str] = &[
    "group",
    "menuitemradio",
    "menuitem",
    "menuitemcheckbox",
    "menu",
    "separator",
];

/// Sorted by role.
const REQUIRED_OWNED: &[(&str, &[&str])] = &[
    ("feed", &["article"]),
    ("grid", TABLE_OWNED),
    ("list", &["listitem"]),
    ("listbox", &["group", "option"]),
    ("menu", MENU_OWNED),
    ("menubar", MENU_OWNED),
    ("row", &["cell", "columnheader", "gridcell", "rowheader"]),
    ("rowgroup", &["row"]),
    ("suggestion", &["insertion", "deletion"]),
    ("table", TABLE_OWNED),
    ("tablist", &["tab"]),
    ("tree", &["group", "treeitem"]),
    ("treegrid", TABLE_OWNED),
];

fn lookup<T: Copy>(table: &[(&str, T)], role: &str, empty: T) -> T {
    table
        .binary_search_by(|(r, _)| cmp_ignore_ascii_case(r, role))
        .map_or(empty, |i| table[i].1)
}

/// Required states and properties (`aria-required-attr`), with their conditions.
pub fn required_attrs(role: &str) -> &'static [RequiredAttr] {
    lookup(REQUIRED_ATTRS, role, &[])
}

/// Roles one of which must be an ancestor (`aria-required-parent`). A `group` entry means a
/// group that itself sits in one of the other listed roles.
pub fn required_context(role: &str) -> &'static [&'static str] {
    lookup(REQUIRED_CONTEXT, role, &[])
}

/// Roles of which at least one must be owned (`aria-required-children`).
pub fn required_owned(role: &str) -> &'static [&'static str] {
    lookup(REQUIRED_OWNED, role, &[])
}
