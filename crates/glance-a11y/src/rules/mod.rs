//! One file per rule, grouped by spec chapter (docs/spec/rules-*.md). To add a rule: write
//! `rules/<group>/<rule>.rs` exporting `pub const RULE: Rule`, list it in ALL, give it checks in
//! rules.json and set `"implemented": true`. A test checks ALL against rules.json.

pub mod buttons_links;
pub mod checks;
pub mod document;
pub mod frames;
pub mod images;
pub mod lists_text;
pub mod media;
pub mod tables;

use crate::engine::rule::Rule;

/// Every implemented rule. Order does not matter: results follow the registry order.
pub const ALL: &[&Rule] = &[
    &buttons_links::button_name::RULE,
    &document::bypass::RULE,
    &document::document_title::RULE,
    &document::html_has_lang::RULE,
    &document::html_lang_valid::RULE,
    &document::html_xml_lang_mismatch::RULE,
    &document::meta_refresh::RULE,
    &document::valid_lang::RULE,
    &frames::frame_focusable_content::RULE,
    &frames::frame_title::RULE,
    &frames::frame_title_unique::RULE,
    &images::area_alt::RULE,
    &images::image_alt::RULE,
    &images::input_image_alt::RULE,
    &images::object_alt::RULE,
    &images::role_img_alt::RULE,
    &images::server_side_image_map::RULE,
    &images::svg_img_alt::RULE,
    &lists_text::blink::RULE,
    &lists_text::definition_list::RULE,
    &lists_text::dlitem::RULE,
    &lists_text::duplicate_id_aria::RULE,
    &lists_text::list::RULE,
    &lists_text::listitem::RULE,
    &lists_text::marquee::RULE,
    &lists_text::p_as_heading::RULE,
    &media::audio_caption::RULE,
    &media::no_autoplay_audio::RULE,
    &media::video_caption::RULE,
    &tables::table_fake_caption::RULE,
    &tables::td_has_header::RULE,
    &tables::td_headers_attr::RULE,
    &tables::th_has_data_cells::RULE,
];
