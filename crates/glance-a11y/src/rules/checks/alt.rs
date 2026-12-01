//! `alt` attribute checks.

use super::role::presentational;
use super::tri;
use crate::engine::rule::Check;

/// Passes when the `alt` attribute is present, empty included. Data null.
pub const HAS_ALT: Check = Check {
    id: "has-alt",
    evaluate: |page, n, _| Ok(tri(page.snapshot().attr(n, "alt").is_some())),
};

/// (none) Fires when `alt` is non-empty and consists only of white space (`&nbsp;` included),
/// unless the element is presentational as `presentational-role` sees it (observed: `<img alt=" " role=none>`
/// passes, and fails again once focusable; black-box: conformance/cases/image-alt/
/// 70-space-alt-presentational.html).
pub const ALT_SPACE_VALUE: Check = Check {
    id: "alt-space-value",
    evaluate: |page, n, _| {
        let alt = page.snapshot().attr(n, "alt");
        let space = alt.is_some_and(|a| !a.is_empty() && a.trim().is_empty());
        Ok(tri(space && !presentational(page, n)?))
    },
};
