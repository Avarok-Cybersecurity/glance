//! Attribute value validation as the `aria-valid-attr-value` check observes it
//! (docs/spec/rules-aria-attrs-valid.md). Whether referenced ids exist is a page fact; this
//! module gives the syntax verdict and, through [`idref_policy`], what the engine must check.

use super::attrs::{AttrValueType, attr_info};

/// Why a value goes to review; [`ReviewKey::message_key`] is the data `messageKey`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewKey {
    /// An empty value on a type that does not allow it: `{messageKey:"empty"}`.
    Empty,
    /// `aria-current` with an unknown token: `{messageKey:"ariaCurrent"}`.
    AriaCurrent,
}

impl ReviewKey {
    pub fn message_key(self) -> &'static str {
        match self {
            ReviewKey::Empty => "empty",
            ReviewKey::AriaCurrent => "ariaCurrent",
        }
    }
}

/// The syntax verdict for one attribute value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrValueCheck {
    Valid,
    Invalid,
    NeedsReview(ReviewKey),
}

/// What the engine must check about the ids an ID-reference attribute names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdRefPolicy {
    /// `aria-controls`, `aria-owns`, `aria-flowto`, `aria-details`, `aria-actions`: fail unless
    /// at least one id exists (except `aria-controls` on a combobox with `aria-expanded="false"`).
    OneMustExist,
    /// `aria-labelledby`, `aria-describedby`: review (`noId`) unless at least one id exists.
    ReviewIfNoneExist,
    /// `aria-activedescendant`: the single id must exist.
    MustExist,
    /// `aria-errormessage` (its own check decides).
    NotChecked,
}

/// The id policy for an ID-reference attribute; `None` for every other attribute.
pub fn idref_policy(name: &str) -> Option<IdRefPolicy> {
    let info = attr_info(name)?;
    if !matches!(
        info.value_type,
        AttrValueType::IdRef | AttrValueType::IdRefs
    ) {
        return None;
    }
    Some(match name {
        "aria-controls" | "aria-owns" | "aria-flowto" | "aria-details" | "aria-actions" => {
            IdRefPolicy::OneMustExist
        }
        "aria-labelledby" | "aria-describedby" => IdRefPolicy::ReviewIfNoneExist,
        "aria-activedescendant" => IdRefPolicy::MustExist,
        _ => IdRefPolicy::NotChecked,
    })
}

/// Validates a raw attribute value against its type. `None` when the attribute is unknown.
/// Values are not trimmed, except that token lists split on ASCII whitespace. Single tokens
/// compare ASCII case-insensitively; tokens of a list compare exactly (`aria-relevant=TEXT`
/// fails: differential cases aria-allowed-attr/39r and 40n under aria-valid-attr-value).
pub fn validate_attr_value(name: &str, value: &str) -> Option<AttrValueCheck> {
    let info = attr_info(name)?;
    if value.is_empty() {
        return Some(if info.allow_empty {
            AttrValueCheck::Valid
        } else {
            AttrValueCheck::NeedsReview(ReviewKey::Empty)
        });
    }
    let ok = match info.value_type {
        AttrValueType::Boolean => is_token(value, &["true", "false"]),
        AttrValueType::Token(list) => {
            if name == "aria-current" && !is_token(value, list) {
                return Some(AttrValueCheck::NeedsReview(ReviewKey::AriaCurrent));
            }
            is_token(value, list)
        }
        AttrValueType::Tokens(list) => {
            let mut tokens = value.split_ascii_whitespace().peekable();
            tokens.peek().is_some() && tokens.all(|t| list.contains(&t))
        }
        AttrValueType::IdRef => value.split_ascii_whitespace().count() <= 1,
        AttrValueType::IdRefs | AttrValueType::String => true,
        AttrValueType::Decimal => is_decimal(value),
        AttrValueType::Int { min } => parse_int(value).is_some_and(|n| n >= i128::from(min)),
    };
    Some(if ok {
        AttrValueCheck::Valid
    } else {
        AttrValueCheck::Invalid
    })
}

fn is_token(value: &str, list: &[&str]) -> bool {
    list.iter().any(|t| t.eq_ignore_ascii_case(value))
}

fn split_sign(s: &str) -> (bool, &str) {
    match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    }
}

/// `[+-]?digits`, saturating far beyond any minimum.
fn parse_int(s: &str) -> Option<i128> {
    let (negative, digits) = split_sign(s);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let magnitude = digits.bytes().fold(0i128, |n, b| {
        n.saturating_mul(10).saturating_add(i128::from(b - b'0'))
    });
    Some(if negative { -magnitude } else { magnitude })
}

/// `[+-]?(digits(.digits*)? | .digits)`: no exponent, no hex, no `Infinity`.
fn is_decimal(s: &str) -> bool {
    let (_, body) = split_sign(s);
    let (int, frac) = match body.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (body, None),
    };
    let digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    let has_digit = !int.is_empty() || frac.is_some_and(|f| !f.is_empty());
    has_digit && digits(int) && frac.is_none_or(digits)
}
