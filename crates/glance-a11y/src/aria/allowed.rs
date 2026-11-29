//! html-aria's allowed roles per element ("ARIA role, state and property allowances").

use super::implicit::{ImplicitRoleContext, lower, select_is_listbox};

/// html-aria's role allowance for an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllowedRoles {
    /// Any role.
    Any,
    /// No role attribute is allowed.
    NoRole,
    /// Only these roles.
    Only(&'static [&'static str]),
}

const NONE_PRES: &[&str] = &["none", "presentation"];
const EMBEDDED: &[&str] = &[
    "application",
    "document",
    "img",
    "image",
    "none",
    "presentation",
];
const LIST_LIKE: &[&str] = &[
    "directory",
    "group",
    "listbox",
    "menu",
    "menubar",
    "none",
    "presentation",
    "radiogroup",
    "tablist",
    "toolbar",
    "tree",
];

/// Allowed roles per html-aria (W3C Recommendation, "ARIA role, state and property
/// allowances"). The spec records no black-box sweep for `aria-allowed-role`; this table is
/// written from html-aria and is the part of this module with the least evidence.
pub fn allowed_roles(tag: &str, ctx: &impl ImplicitRoleContext) -> AllowedRoles {
    use AllowedRoles::{Any, NoRole, Only};
    let mut buf = [0u8; 16];
    let Some(tag) = lower(tag, &mut buf) else {
        return Any;
    };
    match tag {
        "a" if ctx.attr("href").is_some() => Only(&[
            "button",
            "checkbox",
            "menuitem",
            "menuitemcheckbox",
            "menuitemradio",
            "option",
            "radio",
            "switch",
            "tab",
            "treeitem",
            "doc-backlink",
            "doc-biblioref",
            "doc-glossref",
            "doc-noteref",
        ]),
        "article" => Only(&[
            "application",
            "document",
            "feed",
            "main",
            "none",
            "presentation",
            "region",
        ]),
        "aside" => Only(&[
            "doc-dedication",
            "doc-example",
            "doc-footnote",
            "doc-glossary",
            "doc-pullquote",
            "doc-tip",
            "feed",
            "none",
            "note",
            "presentation",
            "region",
            "search",
        ]),
        "audio" | "video" => Only(&["application"]),
        "br" | "wbr" => Only(NONE_PRES),
        "button" => Only(&[
            "checkbox",
            "combobox",
            "gridcell",
            "link",
            "menuitem",
            "menuitemcheckbox",
            "menuitemradio",
            "option",
            "radio",
            "separator",
            "slider",
            "switch",
            "tab",
            "treeitem",
        ]),
        "dialog" => Only(&["alertdialog"]),
        "dl" => Only(&["group", "list", "none", "presentation"]),
        "dt" => Only(&["listitem"]),
        "embed" | "iframe" => Only(EMBEDDED),
        "fieldset" => Only(&["none", "presentation", "radiogroup"]),
        "figcaption" | "header" | "footer" => Only(&["group", "none", "presentation"]),
        "form" => Only(&["none", "presentation", "search"]),
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            Only(&["none", "presentation", "tab", "doc-subtitle"])
        }
        "hr" => Only(&["none", "presentation", "doc-pagebreak"]),
        "img" => match ctx.attr("alt") {
            Some("") => Only(NONE_PRES),
            Some(_) => Only(&[
                "button",
                "checkbox",
                "link",
                "menuitem",
                "menuitemcheckbox",
                "menuitemradio",
                "meter",
                "option",
                "progressbar",
                "radio",
                "scrollbar",
                "separator",
                "slider",
                "switch",
                "tab",
                "treeitem",
                "doc-cover",
            ]),
            None => NoRole,
        },
        "input" => input_allowed(ctx),
        "li" => Only(&[
            "menuitem",
            "menuitemcheckbox",
            "menuitemradio",
            "option",
            "none",
            "presentation",
            "radio",
            "separator",
            "tab",
            "treeitem",
            "doc-biblioentry",
            "doc-endnote",
        ]),
        "menu" | "ol" | "ul" => Only(LIST_LIKE),
        "nav" => Only(&[
            "doc-index",
            "doc-pagelist",
            "doc-toc",
            "menu",
            "menubar",
            "none",
            "presentation",
            "tablist",
        ]),
        "object" => Only(&["application", "document", "img", "image"]),
        "search" => Only(&["form", "group", "none", "presentation", "region", "search"]),
        "select" if select_is_listbox(ctx) => NoRole,
        "select" => Only(&["menu"]),
        "area" | "base" | "body" | "caption" | "col" | "colgroup" | "datalist" | "dd"
        | "details" | "head" | "html" | "label" | "legend" | "link" | "main" | "map" | "math"
        | "meta" | "meter" | "noscript" | "optgroup" | "option" | "picture" | "progress"
        | "script" | "slot" | "source" | "style" | "summary" | "template" | "textarea"
        | "title" | "track" => NoRole,
        _ => Any,
    }
}

fn input_allowed(ctx: &impl ImplicitRoleContext) -> AllowedRoles {
    use AllowedRoles::{NoRole, Only};
    let ty = ctx.attr("type").unwrap_or("text");
    let is = |t: &str| ty.eq_ignore_ascii_case(t);
    let has_list = ctx.attr("list").is_some();
    if is("button") {
        Only(&[
            "checkbox",
            "combobox",
            "link",
            "menuitem",
            "menuitemcheckbox",
            "menuitemradio",
            "option",
            "radio",
            "switch",
            "tab",
        ])
    } else if is("checkbox") {
        Only(&["button", "menuitemcheckbox", "option", "switch"])
    } else if is("image") {
        Only(&[
            "link",
            "menuitem",
            "menuitemcheckbox",
            "menuitemradio",
            "radio",
            "switch",
        ])
    } else if is("radio") {
        Only(&["menuitemradio"])
    } else if has_list {
        NoRole
    } else if is("text") {
        Only(&["combobox", "searchbox", "spinbutton"])
    } else if is("search") {
        Only(&["combobox", "searchbox"])
    } else if is("email") || is("tel") || is("url") {
        Only(&["combobox"])
    } else {
        NoRole
    }
}
