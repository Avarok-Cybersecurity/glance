//! The options of the color-contrast check (docs/spec/rules-visual-color-contrast-2.md
//! § Options). `configure` replaces the whole object, so every key the spec lists is required:
//! a missing or mistyped key is a TypeError, which the engine reports as `error-occurred`
//! (the spec's partial-configure case). `noScroll` is accepted and has no effect (#74).

use serde_json::Value;

use crate::css::LargeTextOptions;
use crate::engine::rule::{CheckError, CheckOptions};

const CHECK: &str = "color-contrast";

/// The expected ratio for one text size, and the optional window outside which a node passes
/// without being judged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Expectation {
    pub expected: f64,
    pub min_threshold: Option<f64>,
    pub max_threshold: Option<f64>,
}

impl Expectation {
    /// True when `ratio` lies outside the configured window (a pass without judgement).
    pub fn excludes(&self, ratio: f64) -> bool {
        self.min_threshold.is_some_and(|t| ratio < t)
            || self.max_threshold.is_some_and(|t| ratio > t)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastOptions {
    pub ignore_unicode: bool,
    pub ignore_length: bool,
    pub ignore_pseudo: bool,
    pub text: LargeTextOptions,
    pub normal: Expectation,
    pub large: Expectation,
    pub pseudo_size_threshold: f64,
    pub shadow_outline_em_max: f64,
    pub text_stroke_em_min: f64,
}

fn field<'v>(o: &'v Value, key: &str) -> Result<&'v Value, CheckError> {
    o.get(key)
        .ok_or_else(|| CheckError::bad_options(CHECK, &alloc::format!("`{key}` is missing")))
}

fn boolean(o: &Value, key: &str) -> Result<bool, CheckError> {
    field(o, key)?
        .as_bool()
        .ok_or_else(|| CheckError::bad_options(CHECK, &alloc::format!("`{key}` is not a boolean")))
}

fn number(o: &Value, key: &str) -> Result<f64, CheckError> {
    field(o, key)?
        .as_f64()
        .ok_or_else(|| CheckError::bad_options(CHECK, &alloc::format!("`{key}` is not a number")))
}

fn optional_number(o: &Value, key: &str) -> Result<Option<f64>, CheckError> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => number(o, key).map(Some),
    }
}

fn expectation(ratios: &Value, size: &str) -> Result<Expectation, CheckError> {
    let o = field(ratios, size)?;
    Ok(Expectation {
        expected: number(o, "expected")?,
        min_threshold: optional_number(o, "minThreshold")?,
        max_threshold: optional_number(o, "maxThreshold")?,
    })
}

impl ContrastOptions {
    pub fn parse(o: &CheckOptions) -> Result<Self, CheckError> {
        let ratios = field(o, "contrastRatio")?;
        Ok(Self {
            ignore_unicode: boolean(o, "ignoreUnicode")?,
            ignore_length: boolean(o, "ignoreLength")?,
            ignore_pseudo: boolean(o, "ignorePseudo")?,
            text: LargeTextOptions {
                bold_value: number(o, "boldValue")?,
                bold_text_pt: number(o, "boldTextPt")?,
                large_text_pt: number(o, "largeTextPt")?,
            },
            normal: expectation(ratios, "normal")?,
            large: expectation(ratios, "large")?,
            pseudo_size_threshold: number(o, "pseudoSizeThreshold")?,
            shadow_outline_em_max: number(o, "shadowOutlineEmMax")?,
            text_stroke_em_min: number(o, "textStrokeEmMin")?,
        })
    }
}
