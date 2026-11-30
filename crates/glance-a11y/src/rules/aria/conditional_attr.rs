//! aria-conditional-attr: `aria-checked` on a native checkbox or radio agrees with its state,
//! and a row of a `table` or `grid` carries none of the treegrid-only row attributes
//! (rules-aria-attrs-allowed.md, tables-elements §3). all: aria-conditional-attr.

use alloc::vec::Vec;
use serde_json::{Value, json};

use super::has_aria_attr_and_visible;
use crate::engine::rule::{Check, CheckError, CheckOptions, CheckOutcome, Rule, Tri};
use crate::facts::focus::input_type_is;
use crate::facts::roles::role;
use crate::page::Page;
use crate::snapshot::NodeId;

/// A native checkbox or radio: `Some(outcome)`; any other element: `None`.
fn native_checked(page: &Page<'_>, n: NodeId) -> Result<Option<CheckOutcome>, CheckError> {
    let snap = page.snapshot();
    let Some(kind) = ["checkbox", "radio"]
        .into_iter()
        .find(|t| snap.is_html(n, "input") && input_type_is(page, n, t))
    else {
        return Ok(None);
    };
    if role(page, n)? != Some(kind) {
        // `<input type=checkbox role=switch>` is not compared (case 10).
        return Ok(Some(CheckOutcome::bare(Tri::True)));
    }
    let native = snap.check_state(n).as_str();
    let agrees = match snap.attr(n, "aria-checked") {
        Some(v)
            if ["true", "false", "mixed"]
                .iter()
                .any(|t| v.eq_ignore_ascii_case(t)) =>
        {
            v.eq_ignore_ascii_case(native)
        }
        _ => true,
    };
    Ok(Some(if agrees {
        CheckOutcome::bare(Tri::True)
    } else {
        CheckOutcome::with_data(
            Tri::False,
            json!({ "messageKey": kind, "checkState": native }),
        )
    }))
}

/// The `invalidTableRowAttrs` option: an array of attribute names.
fn row_attrs(o: &CheckOptions) -> Result<Vec<&str>, CheckError> {
    let bad = || CheckError::bad_options("aria-conditional-attr", "expected invalidTableRowAttrs");
    o.get("invalidTableRowAttrs")
        .and_then(Value::as_array)
        .ok_or_else(bad)?
        .iter()
        .map(|v| v.as_str().ok_or_else(bad))
        .collect()
}

/// The role of the nearest table, grid or treegrid ancestor.
fn owning_table(page: &Page<'_>, n: NodeId) -> Result<Option<&'static str>, CheckError> {
    for a in page.snapshot().ancestors(n) {
        if let Some(r) = role(page, a)?.filter(|r| ["table", "grid", "treegrid"].contains(r)) {
            return Ok(Some(r));
        }
    }
    Ok(None)
}

fn evaluate(page: &Page<'_>, n: NodeId, o: &CheckOptions) -> Result<CheckOutcome, CheckError> {
    if let Some(outcome) = native_checked(page, n)? {
        return Ok(outcome);
    }
    let invalid = row_attrs(o)?;
    if role(page, n)? != Some("row") {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let owner = match owning_table(page, n)? {
        Some(r @ ("table" | "grid")) => r,
        _ => return Ok(CheckOutcome::bare(Tri::True)),
    };
    let snap = page.snapshot();
    let present: Vec<&str> = invalid
        .into_iter()
        .filter(|a| snap.attr(n, a).is_some())
        .collect();
    if present.is_empty() {
        return Ok(CheckOutcome::bare(Tri::True));
    }
    let key = if present.len() == 1 {
        "rowSingular"
    } else {
        "rowPlural"
    };
    let data = json!({ "messageKey": key, "invalidAttrs": present, "ownerRole": owner });
    Ok(CheckOutcome::with_data(Tri::False, data))
}

pub const RULE: Rule = Rule {
    id: "aria-conditional-attr",
    applies: has_aria_attr_and_visible,
    checks: &[Check {
        id: "aria-conditional-attr",
        evaluate,
    }],
    after: None,
};
