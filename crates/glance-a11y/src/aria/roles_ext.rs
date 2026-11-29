//! DPUB-ARIA 1.1 and Graphics ARIA roles, the abstract WAI-ARIA roles, and the roles a
//! standard defines but the engine rejects as author roles, sorted by name.
//! DPUB roles report `landmark` when their superclass is a landmark, `link` for the four
//! link roles, else `structure`; they take only the global attributes
//! (rules-aria-tables-roles.md §1).

use super::role_info::RoleType::{Abstract, Landmark, Link, Structure};
use super::role_info::{DEPR, NFC, NP, PRES, RoleInfo, RoleKind, row};

const fn abstract_role(name: &'static str, flags: u8) -> RoleInfo {
    RoleInfo {
        kind: RoleKind::Abstract,
        ..row(name, Abstract, flags, &[])
    }
}

const fn rejected(name: &'static str, flags: u8) -> RoleInfo {
    RoleInfo {
        kind: RoleKind::Rejected,
        ..row(name, Structure, flags, &[])
    }
}

pub(crate) const ROLES: &[RoleInfo] = &[
    abstract_role("command", 0),
    abstract_role("composite", 0),
    row("doc-abstract", Structure, 0, &[]),
    row("doc-acknowledgments", Landmark, 0, &[]),
    row("doc-afterword", Landmark, 0, &[]),
    row("doc-appendix", Landmark, 0, &[]),
    row("doc-backlink", Link, NFC, &[]),
    row("doc-biblioentry", Structure, DEPR, &[]),
    row("doc-bibliography", Landmark, 0, &[]),
    row("doc-biblioref", Link, NFC, &[]),
    row("doc-chapter", Landmark, 0, &[]),
    row("doc-colophon", Structure, 0, &[]),
    row("doc-conclusion", Landmark, 0, &[]),
    row("doc-cover", Structure, 0, &[]),
    row("doc-credit", Structure, 0, &[]),
    row("doc-credits", Landmark, 0, &[]),
    row("doc-dedication", Structure, 0, &[]),
    row("doc-endnote", Structure, DEPR, &[]),
    row("doc-endnotes", Landmark, 0, &[]),
    row("doc-epigraph", Structure, 0, &[]),
    row("doc-epilogue", Landmark, 0, &[]),
    row("doc-errata", Landmark, 0, &[]),
    row("doc-example", Structure, 0, &[]),
    row("doc-footnote", Structure, 0, &[]),
    row("doc-foreword", Landmark, 0, &[]),
    row("doc-glossary", Landmark, 0, &[]),
    row("doc-glossref", Link, NFC, &[]),
    row("doc-index", Landmark, 0, &[]),
    row("doc-introduction", Landmark, 0, &[]),
    row("doc-noteref", Link, NFC, &[]),
    row("doc-notice", Structure, 0, &[]),
    row("doc-pagebreak", Structure, PRES, &[]),
    rejected("doc-pagefooter", 0),
    rejected("doc-pageheader", 0),
    row("doc-pagelist", Landmark, 0, &[]),
    row("doc-part", Landmark, 0, &[]),
    row("doc-preface", Landmark, 0, &[]),
    row("doc-prologue", Landmark, 0, &[]),
    row("doc-pullquote", Structure, 0, &[]),
    row("doc-qna", Structure, 0, &[]),
    row("doc-subtitle", Structure, 0, &[]),
    row("doc-tip", Structure, 0, &[]),
    row("doc-toc", Landmark, 0, &[]),
    rejected("generic", NP),
    row("graphics-document", Structure, 0, &[]),
    row("graphics-object", Structure, NFC, &[]),
    row("graphics-symbol", Structure, PRES, &[]),
    abstract_role("input", 0),
    abstract_role("landmark", 0),
    abstract_role("range", 0),
    abstract_role("roletype", 0),
    abstract_role("section", NFC),
    abstract_role("sectionhead", NFC),
    abstract_role("select", 0),
    abstract_role("structure", 0),
    abstract_role("widget", 0),
    abstract_role("window", 0),
];
