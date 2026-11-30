//! The core's run options: what the API layer resolved from `run` options, `configure` and
//! rules.json. Every field is required, except `fast`, whose absence means exact mode; the API
//! layer is the place that applies defaults.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde::Deserialize;
use serde_json::Value;

use super::meta::Impact;

/// A selected rule with its effective (possibly configured) settings.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuleRun {
    pub id: String,
    pub impact: Impact,
    pub review_on_fail: bool,
    /// Report every applicable node with its raw check values instead of classifying them,
    /// for rules whose check list also holds checks evaluated in JS (super::external).
    pub raw: bool,
}

/// A check's effective settings.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRun {
    pub enabled: bool,
    pub options: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResultGroup {
    Violations,
    Incomplete,
    Passes,
    Inapplicable,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunOptions {
    /// Rules to run, in the order results list them (registry order).
    pub rules: Vec<RuleRun>,
    /// Settings of every check the selected rules use.
    pub checks: BTreeMap<String, CheckRun>,
    /// The context is the whole page, so page-level rules run.
    pub page: bool,
    /// This window is the one the run started in; frames are tested with `false`.
    pub initiator: bool,
    /// Every frame hosting this document is in the focus order (`true` in the window the run
    /// started in, which no frame hosts).
    pub in_focus_order: bool,
    /// The frame hosting this document is large enough to show content (`true` in the window
    /// the run started in, which no frame hosts).
    pub host_shown: bool,
    pub selectors: bool,
    pub ancestry: bool,
    pub xpath: bool,
    pub absolute_paths: bool,
    /// Groups that keep every node; `None` keeps every node of every group.
    pub result_types: Option<Vec<ResultGroup>>,
    /// Fast mode (the `fast` run option): a rule or fact may trade exactness for speed, but
    /// only by missing a finding or reporting it as incomplete, never by adding a violation.
    /// Every trade is listed in conformance/fast/trades.json. Absent means exact mode.
    #[serde(default)]
    pub fast: bool,
}

impl RunOptions {
    /// Parses the JSON the API layer sends.
    pub fn from_json(json: &str) -> Result<Self, super::EngineError> {
        serde_json::from_str(json)
            .map_err(|e| super::EngineError::new(alloc::format!("run options: {e}")))
    }

    /// The options of a default whole-page run of `ids`, with rules.json impacts and check
    /// options: what the API layer sends when nothing was configured.
    pub fn for_rules(ids: &[&str]) -> Result<Self, super::EngineError> {
        let mut rules = Vec::new();
        let mut checks = BTreeMap::new();
        for id in ids {
            let meta =
                super::meta::rule_meta(id).ok_or_else(|| super::EngineError::unknown_rule(id))?;
            rules.push(RuleRun {
                id: String::from(*id),
                impact: meta.impact,
                review_on_fail: false,
                raw: false,
            });
            for c in meta.checks {
                let cm = super::meta::check_meta(c.id)
                    .ok_or_else(|| super::EngineError::unknown_check(c.id))?;
                let options = serde_json::from_str(cm.default_options)
                    .map_err(|e| super::EngineError::new(alloc::format!("{}: {e}", c.id)))?;
                checks.insert(
                    String::from(c.id),
                    CheckRun {
                        enabled: true,
                        options,
                    },
                );
            }
        }
        Ok(Self {
            rules,
            checks,
            page: true,
            initiator: true,
            in_focus_order: true,
            host_shown: true,
            selectors: true,
            ancestry: false,
            xpath: false,
            absolute_paths: false,
            result_types: None,
            fast: false,
        })
    }
}
