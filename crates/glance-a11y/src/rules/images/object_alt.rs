//! object-alt: every rendered `<object data>` that shows no fallback content and that assistive
//! technology can reach has a text alternative (WCAG 1.1.1). Fallback content is shown when any
//! node inside has a box (an empty span, hidden-from-AT text and `visibility:hidden` content
//! count); an object whose data loaded shows the resource, not its content
//! (facts::images::object_shows_fallback). White space alone is not fallback.
//! The MIME type does not matter. any: aria-label, aria-labelledby, non-empty-title, presentational-role.

use super::super::checks::{ARIA_LABEL, ARIA_LABELLEDBY, NON_EMPTY_TITLE, PRESENTATIONAL_ROLE};
use crate::engine::rule::{CheckError, Rule};
use crate::facts::at::is_hidden_for_at;
use crate::facts::images::object_shows_fallback;
use crate::page::Page;
use crate::snapshot::NodeId;

fn applies(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    let excluding_role = snap
        .attr(n, "role")
        .map(str::trim)
        .is_some_and(|r| EXCLUDING_ROLES.iter().any(|x| x.eq_ignore_ascii_case(r)));
    Ok(snap.is_html(n, "object")
        && snap.attr(n, "data").is_some()
        && !excluding_role
        && !is_hidden_for_at(page, n)?
        && !object_shows_fallback(page, n)?)
}

/// `role` values (the whole attribute, trimmed, ASCII case ignored) that leave an object out
/// (observed; DPUB roles, widgets such as `link`, `img`, `generic`, unknown and multi-token
/// values keep it).
const EXCLUDING_ROLES: &[&str] = &[
    "alert",
    "article",
    "banner",
    "blockquote",
    "caption",
    "cell",
    "code",
    "columnheader",
    "comment",
    "complementary",
    "contentinfo",
    "definition",
    "deletion",
    "directory",
    "document",
    "emphasis",
    "feed",
    "figure",
    "form",
    "graphics-document",
    "graphics-object",
    "graphics-symbol",
    "grid",
    "gridcell",
    "group",
    "heading",
    "insertion",
    "list",
    "listitem",
    "log",
    "main",
    "mark",
    "marquee",
    "math",
    "menu",
    "menubar",
    "navigation",
    "note",
    "paragraph",
    "radiogroup",
    "region",
    "row",
    "rowgroup",
    "rowheader",
    "scrollbar",
    "search",
    "sectionfooter",
    "sectionheader",
    "separator",
    "status",
    "strong",
    "subscript",
    "suggestion",
    "superscript",
    "tab",
    "table",
    "tablist",
    "tabpanel",
    "term",
    "text",
    "time",
    "timer",
    "tooltip",
    "tree",
    "treegrid",
];

pub const RULE: Rule = Rule {
    id: "object-alt",
    applies,
    checks: &[
        ARIA_LABEL,
        ARIA_LABELLEDBY,
        NON_EMPTY_TITLE,
        PRESENTATIONAL_ROLE,
    ],
    after: None,
};
