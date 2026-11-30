//! `non-empty-alt`: passes when `alt` is non-empty after trimming; fails with `messageKey`
//! `noAttr` (absent) or `emptyAttr` (empty or white space only).

use serde_json::json;

use super::attr_message_key;
use crate::engine::rule::{Check, CheckOutcome, Tri};

pub const NON_EMPTY_ALT: Check = Check {
    id: "non-empty-alt",
    evaluate: |page, n, _| {
        Ok(match attr_message_key(page.snapshot().attr(n, "alt")) {
            None => CheckOutcome::bare(Tri::True),
            Some(key) => CheckOutcome::with_data(Tri::False, json!({ "messageKey": key })),
        })
    },
};
