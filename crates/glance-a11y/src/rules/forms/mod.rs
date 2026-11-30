//! Form rules (docs/spec/rules-names-forms-fields.md, rules-names-forms-misc.md).

pub mod autocomplete_valid;
pub mod form_field_multiple_labels;
pub mod label;
pub mod label_content_name_mismatch;
mod mismatch_text;
pub mod nested_interactive;
pub mod select_name;

use crate::facts::focus::input_type_is;
use crate::page::Page;
use crate::snapshot::NodeId;

/// An `<input>` whose effective type (ASCII case-insensitive) is one of `types`.
pub(crate) fn input_of_type(page: &Page<'_>, n: NodeId, types: &[&str]) -> bool {
    page.snapshot().is_html(n, "input") && types.iter().any(|t| input_type_is(page, n, t))
}
