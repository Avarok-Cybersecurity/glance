//! One file per rule, grouped by spec chapter (docs/spec/rules-*.md). To add a rule: write
//! `rules/<group>/<rule>.rs` exporting `pub const RULE: Rule`, list it in ALL, give it checks in
//! rules.json and set `"implemented": true`. A test checks ALL against rules.json.

pub mod aria;
pub mod buttons_links;
pub mod checks;
pub mod document;
pub mod images;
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
    &buttons_links::button_name::RULE,
    &document::document_title::RULE,
    &document::html_has_lang::RULE,
    &images::image_alt::RULE,
    &lists_text::blink::RULE,
];
