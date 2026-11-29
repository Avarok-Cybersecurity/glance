//! The registry: every implemented Rule, found by id. Rule files are listed in crate::rules.

use super::meta::{RuleMeta, rule_meta};
use super::rule::Rule;
use crate::rules::ALL;

/// The implementation and metadata of an implemented rule.
pub fn lookup(id: &str) -> Option<(&'static Rule, &'static RuleMeta)> {
    let rule = ALL.iter().copied().find(|r| r.id == id)?;
    let meta = rule_meta(id)?;
    meta.implemented.then_some((rule, meta))
}
