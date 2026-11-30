//! One file per rule, grouped by spec chapter (docs/spec/rules-*.md). To add a rule: write
//! `rules/<group>/<rule>.rs` exporting `pub const RULE: Rule`, list it in ALL, give it checks in
//! rules.json and set `"implemented": true`. A test checks ALL against rules.json.

pub mod aria;
pub mod aria_names;
pub mod buttons_links;
pub mod checks;
pub mod document;
pub mod forms;
pub mod images;
pub mod layout;
pub mod lists_text;

use crate::engine::rule::Rule;

/// Every implemented rule. Order does not matter: results follow the registry order.
pub const ALL: &[&Rule] = &[
    &aria::allowed_attr::RULE,
    &aria::braille_equivalent::RULE,
    &aria::conditional_attr::RULE,
    &aria::deprecated_role::RULE,
    &aria::hidden_body::RULE,
    &aria::hidden_focus::RULE,
    &aria::prohibited_attr::RULE,
    &aria::required_attr::RULE,
    &aria::required_children::RULE,
    &aria::required_parent::RULE,
    &aria::roledescription::RULE,
    &aria::roles::RULE,
    &aria::valid_attr::RULE,
    &aria::valid_attr_value::RULE,
    &aria_names::command_name::RULE,
    &aria_names::input_field_name::RULE,
    &aria_names::meter_name::RULE,
    &aria_names::progressbar_name::RULE,
    &aria_names::tab_name::RULE,
    &aria_names::toggle_field_name::RULE,
    &aria_names::tooltip_name::RULE,
    &buttons_links::button_name::RULE,
    &buttons_links::input_button_name::RULE,
    &buttons_links::link_name::RULE,
    &buttons_links::summary_name::RULE,
    &document::document_title::RULE,
    &document::html_has_lang::RULE,
    &forms::autocomplete_valid::RULE,
    &forms::form_field_multiple_labels::RULE,
    &forms::label::RULE,
    &forms::label_content_name_mismatch::RULE,
    &forms::nested_interactive::RULE,
    &forms::select_name::RULE,
    &images::image_alt::RULE,
    &layout::avoid_inline_spacing::RULE,
    &layout::css_orientation_lock::RULE,
    &layout::link_in_text_block::RULE,
    &layout::meta_viewport::RULE,
    &layout::scrollable_region_focusable::RULE,
    &layout::target_size::RULE,
    &lists_text::blink::RULE,
];
