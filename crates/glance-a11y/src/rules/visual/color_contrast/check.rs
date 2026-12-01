//! The `color-contrast` check: pass, fail or incomplete with the data shapes of
//! docs/spec/rules-visual-color-contrast-1.md § The check result, key order included.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{Map, Value, json};

use super::background::{Background, background};
use super::compose::foreground_color;
use super::control::is_empty_entry;
use super::foreground::text_color;
use super::options::ContrastOptions;
use super::pseudo::has_large_pseudo;
use super::px;
use super::shadow::sort;
use super::subject::{
    Subject, collapsed_box, in_closed_details, shown_text, subject, text_is_painted,
};
use super::text::{TextClass, classify, visible_length};
use crate::css::{
    Rgba, contrast_ratio, floor_ratio_2dp, font_weight_label, format_expected_ratio,
    format_font_size, is_large_text, parse_text_shadows,
};
use crate::engine::rule::{CheckError, CheckOptions, CheckOutcome, Tri, undefined};
use crate::host::Pseudo;
use crate::page::Page;
use crate::snapshot::NodeId;

/// Size facts every data shape but `nonBmp` carries.
struct Sizes {
    font_size: String,
    font_weight: &'static str,
    expected: f64,
}

fn outcome(result: Tri, data: Map<String, Value>, related: Vec<NodeId>) -> CheckOutcome {
    CheckOutcome {
        result,
        data: Value::Object(data),
        related,
    }
}

fn key_only(key: &str) -> CheckOutcome {
    CheckOutcome::with_data(Tri::Undefined, json!({ "messageKey": key }))
}

fn sized(sizes: &Sizes, ratio: Option<f64>, key: Option<&str>) -> Map<String, Value> {
    let mut m = Map::new();
    if let Some(r) = ratio {
        m.insert("contrastRatio".into(), json!(r));
    }
    m.insert("fontSize".into(), json!(sizes.font_size));
    m.insert("fontWeight".into(), json!(sizes.font_weight));
    if let Some(k) = key {
        m.insert("messageKey".into(), json!(k));
    }
    m.insert(
        "expectedContrastRatio".into(),
        json!(format_expected_ratio(sizes.expected)),
    );
    m
}

/// The `messageKey` of the full data shape: present without a value (passes), `null` (plain
/// failures) or named.
#[derive(Clone, Copy)]
enum Key {
    Undefined,
    Null,
    Named(&'static str),
}

fn opt_hex(c: Option<Rgba>) -> Value {
    c.map_or_else(undefined, |c| json!(c.to_hex()))
}

/// The full data shape: `fgColor, bgColor, contrastRatio, fontSize, fontWeight, messageKey,
/// expectedContrastRatio, shadowColor, colorParse`, unknown values present as `undefined`.
fn full(
    colors: Option<(Rgba, Rgba)>,
    ratio: f64,
    sizes: &Sizes,
    key: Key,
    shadow: Option<Rgba>,
) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("fgColor".into(), opt_hex(colors.map(|c| c.0)));
    m.insert("bgColor".into(), opt_hex(colors.map(|c| c.1)));
    m.insert("contrastRatio".into(), json!(ratio));
    m.insert("fontSize".into(), json!(sizes.font_size));
    m.insert("fontWeight".into(), json!(sizes.font_weight));
    let key = match key {
        Key::Undefined => undefined(),
        Key::Null => Value::Null,
        Key::Named(k) => json!(k),
    };
    m.insert("messageKey".into(), key);
    m.insert(
        "expectedContrastRatio".into(),
        json!(format_expected_ratio(sizes.expected)),
    );
    m.insert("shadowColor".into(), opt_hex(shadow));
    m.insert("colorParse".into(), undefined());
    m
}

pub fn evaluate(
    page: &Page<'_>,
    n: NodeId,
    options: &CheckOptions,
) -> Result<CheckOutcome, CheckError> {
    let opts = ContrastOptions::parse(options)?;
    let subject =
        subject(page, n).ok_or_else(|| CheckError::new("Error", "not a color-contrast subject"))?;
    let control = subject == Subject::Control;
    if control && (!text_is_painted(page, n, subject)? || in_closed_details(page, n)) {
        return Ok(CheckOutcome::with_data(
            Tri::True,
            json!({ "messageKey": "hidden" }),
        ));
    }
    let text = shown_text(page, n, subject);
    let class = classify(&text);
    if !control && class == TextClass::Symbols && opts.ignore_unicode {
        return Ok(key_only("nonBmp"));
    }
    // What replaces an undecided or failed result: an empty entry field, or one-character text
    // (probed: x-empty-value, x-short-unknown); a control's value is never "short".
    let empty = control && is_empty_entry(page, n);
    let short = !control && !opts.ignore_length && visible_length(&text) == 1;
    let instead = (empty || short).then_some(if empty {
        "emptyValue"
    } else {
        "shortTextContent"
    });
    let style = page.style(n, Pseudo::None);
    let font_size = px(style.font_size()?)
        .ok_or_else(|| CheckError::new("Error", "computed font-size is not in px"))?;
    let weight = style.font_weight()?;
    let large = is_large_text(font_size, weight, &opts.text);
    let expect = if large { opts.large } else { opts.normal };
    let sizes = Sizes {
        font_size: format_font_size(font_size),
        font_weight: font_weight_label(weight, opts.text.bold_value),
        expected: expect.expected,
    };
    let shadow_list = parse_text_shadows(style.text_shadow()?)
        .map_err(|e| CheckError::new("Error", alloc::format!("text-shadow: {e:?}")))?;
    // Shadows are measured against the whole-px font size: at 18.72px every probed blur
    // matches the 18px curve exactly (rules-visual-color-contrast-2.md § Text shadows).
    let shadow_fs = libm::trunc(font_size);
    let shadows = sort(&shadow_list, shadow_fs, opts.shadow_outline_em_max);
    if shadows.complex {
        return Ok(key_only("complexTextShadows"));
    }
    if !opts.ignore_pseudo && has_large_pseudo(page, n, n, opts.pseudo_size_threshold)? {
        let data = sized(&sizes, None, Some("pseudoContent"));
        return Ok(outcome(Tri::Undefined, data, alloc::vec![n]));
    }
    if !control && collapsed_box(page, n)?.is_some() {
        // One-character text names its length here too (probed: x-collapsed-short).
        let key = instead.map_or(Key::Undefined, Key::Named);
        let data = full(None, 0.0, &sizes, key, None);
        return Ok(outcome(Tri::Undefined, data, Vec::new()));
    }
    let pseudo = (!opts.ignore_pseudo).then_some(opts.pseudo_size_threshold);
    let (page_bg, related, layers) = match background(page, n, subject, pseudo)? {
        Background::Color {
            color,
            related,
            layers,
        } => (color, related, layers),
        Background::Unknown {
            key: "pseudoContent",
            related,
        } => {
            let data = sized(&sizes, None, Some("pseudoContent"));
            return Ok(outcome(Tri::Undefined, data, related));
        }
        Background::Unknown { key, related } => {
            let data = full(None, 0.0, &sizes, Key::Named(instead.unwrap_or(key)), None);
            return Ok(outcome(Tri::Undefined, data, related));
        }
    };
    let bg = shadows.background(page_bg, shadow_fs);
    let mut own = text_color(page, n, font_size, opts.text_stroke_em_min)?;
    if own.is_transparent()
        && let Some(g) = shadows.glyph
    {
        own = g;
    }
    let fg = foreground_color(page, n, own, &layers, bg)?;
    let outline = shadows.outline(page_bg, shadow_fs);
    let (ratio, key) = contrast_of(fg, bg, outline);
    if expect.excludes(ratio) {
        let data = json!({ "contrastRatio": ratio });
        return Ok(CheckOutcome::with_data(Tri::True, data));
    }
    let colors = Some((fg, bg));
    let shown = floor_ratio_2dp(ratio);
    if ratio >= expect.expected {
        let data = full(colors, shown, &sizes, Key::Undefined, outline);
        return Ok(outcome(Tri::True, data, Vec::new()));
    }
    let (result, key) = if shown <= 1.0 {
        (Tri::Undefined, Key::Named("equalRatio"))
    } else if let Some(k) = instead {
        (Tri::Undefined, Key::Named(k))
    } else {
        (Tri::False, key.map_or(Key::Null, Key::Named))
    };
    let data = full(colors, shown, &sizes, key, outline);
    Ok(outcome(result, data, related))
}

/// The ratio that decides, and the message key that names it: text on background (null),
/// text on its outline shadow (`fgOnShadowColor`), or outline on background
/// (`shadowOnBgColor`); the highest wins, text-on-shadow before shadow-on-background on a tie.
fn contrast_of(fg: Rgba, bg: Rgba, outline: Option<Rgba>) -> (f64, Option<&'static str>) {
    let plain = contrast_ratio(fg, bg);
    let Some(s) = outline else {
        return (plain, None);
    };
    let on_shadow = contrast_ratio(fg, s);
    let shadow_on_bg = contrast_ratio(s, bg);
    if plain >= on_shadow && plain >= shadow_on_bg {
        (plain, None)
    } else if on_shadow >= shadow_on_bg {
        (on_shadow, Some("fgOnShadowColor"))
    } else {
        (shadow_on_bg, Some("shadowOnBgColor"))
    }
}
