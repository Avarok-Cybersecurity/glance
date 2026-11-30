//! Checks shared by many rules, each a `Check` constant keyed by its rules.json id. A rule lists
//! the ones it uses in its `checks` slice; their group (any/all/none), options and messages come
//! from rules.json. Semantics: rules-structure-media-images.md and
//! rules-names-forms-buttons-links.md (shared checks tables), rules-aria-names.md (name checks).
//!
//! To add a shared check: write its evaluate function in the module for its family, export a
//! `pub const`, and give it an entry in rules.json's `checks`.

mod alt;
mod fields;
mod labels;
mod names;
mod non_empty_alt;
mod role;
mod valid_lang;

pub use alt::{ALT_SPACE_VALUE, HAS_ALT};
pub use fields::{
    FOCUSABLE_NO_NAME, HIDDEN_EXPLICIT_LABEL, NO_IMPLICIT_EXPLICIT_LABEL, NON_EMPTY_PLACEHOLDER,
};
pub use labels::{EXPLICIT_LABEL, IMPLICIT_LABEL};
pub use names::{
    ARIA_LABEL, ARIA_LABELLEDBY, BUTTON_HAS_VISIBLE_TEXT, HAS_VISIBLE_TEXT, NON_EMPTY_TITLE,
};
pub use non_empty_alt::NON_EMPTY_ALT;
pub use role::PRESENTATIONAL_ROLE;
pub use valid_lang::VALID_LANG;

use crate::engine::rule::{CheckOutcome, Tri};

/// A data-less outcome from a boolean.
pub fn tri(pass: bool) -> CheckOutcome {
    CheckOutcome::bare(if pass { Tri::True } else { Tri::False })
}

/// `{"messageKey": "noAttr"}` when the attribute is absent, `{"messageKey": "emptyAttr"}` when
/// it is empty or white space only, `None` when it holds text.
pub fn attr_message_key(value: Option<&str>) -> Option<&'static str> {
    match value {
        None => Some("noAttr"),
        Some(v) if v.trim().is_empty() => Some("emptyAttr"),
        Some(_) => None,
    }
}
