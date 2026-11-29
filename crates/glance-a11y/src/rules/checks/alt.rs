//! `alt` attribute checks.

use super::tri;
use crate::engine::rule::Check;

/// Passes when the `alt` attribute is present, empty included. Data null.
pub const HAS_ALT: Check = Check {
    id: "has-alt",
    evaluate: |page, n, _| Ok(tri(page.snapshot().attr(n, "alt").is_some())),
};

/// (none) Fires when `alt` is non-empty and consists only of white space (`&nbsp;` included).
pub const ALT_SPACE_VALUE: Check = Check {
    id: "alt-space-value",
    evaluate: |page, n, _| {
        let alt = page.snapshot().attr(n, "alt");
        Ok(tri(
            alt.is_some_and(|a| !a.is_empty() && a.trim().is_empty())
        ))
    },
};
