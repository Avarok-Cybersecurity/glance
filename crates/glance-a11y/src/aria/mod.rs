//! WAI-ARIA 1.2 and ARIA-in-HTML tables (docs/spec/rules-aria-tables-*.md, concepts-aria-tables.md).

use core::cmp::Ordering;

/// Byte-wise comparison of two strings after ASCII lower-casing, the order the sorted tables
/// in this crate use for binary search.
pub fn cmp_ignore_ascii_case(a: &str, b: &str) -> Ordering {
    a.bytes()
        .map(|c| c.to_ascii_lowercase())
        .cmp(b.bytes().map(|c| c.to_ascii_lowercase()))
}
