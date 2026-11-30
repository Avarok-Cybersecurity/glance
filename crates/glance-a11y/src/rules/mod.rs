//! One file per rule, grouped by spec chapter (docs/spec/rules-*.md). To add a rule: write
//! `rules/<group>/<rule>.rs` exporting `pub const RULE: Rule`, list it in ALL, give it checks in
//! rules.json and set `"implemented": true`. A test checks ALL against rules.json.

pub mod buttons_links;
pub mod checks;
pub mod document;
pub mod images;
pub mod layout;
pub mod lists_text;

use crate::engine::rule::Rule;

/// Every implemented rule. Order does not matter: results follow the registry order.
pub const ALL: &[&Rule] = &[
    &layout::avoid_inline_spacing::RULE,
    &layout::css_orientation_lock::RULE,
    &buttons_links::button_name::RULE,
    &document::document_title::RULE,
    &document::html_has_lang::RULE,
    &images::image_alt::RULE,
    &layout::link_in_text_block::RULE,
    &layout::meta_viewport::RULE,
    &layout::scrollable_region_focusable::RULE,
    &layout::target_size::RULE,
    &lists_text::blink::RULE,
];
