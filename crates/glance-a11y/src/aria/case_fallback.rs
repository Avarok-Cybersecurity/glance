//! Attributes whose token values some browsers match case-sensitively, with the value such a
//! browser falls back to for a token it does not recognise (observed black box under
//! aria-allowed-attr, `messageKey: "caseSensitive"`; differential cases
//! aria-allowed-attr/29 and 34-40). A value with an upper-case letter needs review when the
//! fallback happens to equal its lower-cased form, and fails otherwise.

/// Sorted by attribute name.
const FALLBACKS: &[(&str, &str)] = &[
    ("aria-busy", "false"),
    ("aria-checked", "undefined"),
    ("aria-current", "true"),
    ("aria-multiline", "false"),
    ("aria-pressed", "undefined"),
    ("aria-readonly", "true"),
    ("aria-relevant", "additions text"),
    ("aria-required", "true"),
    ("aria-sort", "none"),
];

/// The value a case-sensitive browser uses for an unrecognised token of `attr`; `None` for
/// attributes every browser matches without regard to case.
pub fn case_sensitive_fallback(attr: &str) -> Option<&'static str> {
    FALLBACKS
        .binary_search_by(|(name, _)| name.cmp(&attr))
        .ok()
        .map(|i| FALLBACKS[i].1)
}

/// How a case-sensitive browser reads the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseVerdict {
    /// All lower case, or an attribute matched without regard to case.
    Fine,
    /// Upper case, but the fallback means the same: needs review.
    SameByFallback,
    /// Upper case, and the fallback means something else.
    Misread,
}

pub fn case_verdict(attr: &str, value: &str) -> CaseVerdict {
    match case_sensitive_fallback(attr) {
        Some(fallback) if value.bytes().any(|b| b.is_ascii_uppercase()) => {
            if value.eq_ignore_ascii_case(fallback) {
                CaseVerdict::SameByFallback
            } else {
                CaseVerdict::Misread
            }
        }
        _ => CaseVerdict::Fine,
    }
}
