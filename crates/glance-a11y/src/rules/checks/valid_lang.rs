//! `valid-lang` (none): fires when a checked attribute holds a language tag whose primary
//! subtag is not known. Options: `attributes`, the attributes to check (rules.json default
//! `["lang", "xml:lang"]`), and `value`, an optional list of accepted primary codes that
//! replaces the IANA registry. Empty values are not judged; white space alone is invalid. On an element other than the root
//! `<html>` that has no text (its content gives none and it is not an `<img alt>`), nothing is
//! judged and the check does not fire. Data when firing: one string per bad attribute,
//! `name="value"`.

use alloc::format;
use alloc::vec::Vec;

use serde_json::Value;

use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Tri};
use crate::facts::name::subtree_text;
use crate::lang::{is_valid_lang, is_valid_lang_in};
use crate::page::Page;
use crate::snapshot::NodeId;

fn strings<'o>(options: &'o CheckOptions, key: &str) -> Result<Option<Vec<&'o str>>, CheckError> {
    let Some(v) = options.get(key) else {
        return Ok(None);
    };
    let bad = || CheckError::bad_options("valid-lang", "lists must hold strings");
    let list = v.as_array().ok_or_else(bad)?;
    list.iter()
        .map(|x| x.as_str().ok_or_else(bad))
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn has_text(page: &Page<'_>, n: NodeId) -> Result<bool, CheckError> {
    let snap = page.snapshot();
    if snap.parent(n).is_none() {
        return Ok(true);
    }
    let alt = snap.is_html(n, "img") && snap.attr(n, "alt").is_some_and(|a| !a.trim().is_empty());
    Ok(alt || !subtree_text(page, n)?.is_empty())
}

fn evaluate(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let attributes = strings(options, "attributes")?
        .ok_or_else(|| CheckError::bad_options("valid-lang", "`attributes` must be an array"))?;
    let codes = strings(options, "value")?;
    if !has_text(page, n)? {
        return Ok(CheckOutcome::bare(Tri::False));
    }
    let valid = |v: &str| match &codes {
        Some(c) => is_valid_lang_in(v, c),
        None => is_valid_lang(v),
    };
    let snap = page.snapshot();
    let bad: Vec<Value> = attributes
        .iter()
        .filter_map(|&a| snap.attr(n, a).map(|v| (a, v)))
        .filter(|(_, v)| !v.is_empty() && !valid(v))
        .map(|(a, v)| Value::String(format!("{a}=\"{v}\"")))
        .collect::<Vec<_>>();
    Ok(if bad.is_empty() {
        CheckOutcome::bare(Tri::False)
    } else {
        CheckOutcome::with_data(Tri::True, Value::Array(bad))
    })
}

pub const VALID_LANG: Check = Check {
    id: "valid-lang",
    evaluate,
};
