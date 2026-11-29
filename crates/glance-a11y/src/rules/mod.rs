//! One file per rule, grouped by spec chapter (docs/spec/rules-*.md). To add a rule: write
//! `rules/<group>/<rule>.rs` exporting `pub const RULE: Rule`, list it in ALL, give it checks in
//! rules.json and set `"implemented": true`. A test checks ALL against rules.json.

pub mod document;
pub mod lists_text;

use crate::engine::rule::Rule;

/// Every implemented rule. Order does not matter: results follow the registry order.
pub const ALL: &[&Rule] = &[
    &document::document_title::RULE,
    &document::html_has_lang::RULE,
    &lists_text::blink::RULE,
];
