//! The text color-contrast judges: an element's own text nodes, or a form control's shown value,
//! and how its characters are classed (docs/spec/rules-visual-color-contrast-1.md § Applicability
//! item 4, -3.md § Text length and Unicode).
//!
//! The classes are glance's reading of the observed cases, not a Unicode property table:
//! punctuation alone is not text (`!?`, `—`, `…`, `、`, `€`); emoji alone is not text (😀);
//! symbol blocks and private use alone are "symbols" (`→`, `★★★`, `∑∫`, `℃`, `₹`, U+E000:
//! `nonBmp`). Mixed with letters, all of these are text (#u-mixed).

use alloc::string::String;

use super::emoji::is_bmp_emoji;
use crate::page::Page;
use crate::snapshot::NodeId;

/// What a run of text is made of, once white space is removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextClass {
    /// Nothing but white space.
    Empty,
    /// Only punctuation, or only emoji (with or without punctuation): not tested.
    NotText,
    /// Only symbol or private-use characters (punctuation allowed): `nonBmp`.
    Symbols,
    /// Anything else.
    Text,
}

/// Punctuation, and the few common symbols, that are not text on their own (probed one
/// character at a time, x-punct): ASCII punctuation; the general, supplemental and CJK
/// punctuation blocks and the katakana middle dot; small-form, fullwidth and halfwidth
/// punctuation; `¢ £ ¥ € © ® ™ § ±`.
/// Other Latin-1 signs (`¿ · ° × ¶ « »`), CJK iteration and tone marks and the variation
/// selectors are text.
fn is_ascii_punct(c: char) -> bool {
    c.is_ascii_punctuation()
        || matches!(
            c as u32,
            0x2000..=0x206F
                | 0x2E00..=0x2E7F
                | 0x3000..=0x3004
                | 0x3008..=0x3020
                | 0x3030
                | 0x3036..=0x3037
                | 0x303D..=0x303F
                | 0x30FB
                | 0xFE10..=0xFE1F
                | 0xFE30..=0xFE6F
                | 0xFF01..=0xFF0F
                | 0xFF1A..=0xFF20
                | 0xFF3B..=0xFF40
                | 0xFF5B..=0xFF65
        )
        || matches!(c, '¢' | '£' | '¥' | '€' | '©' | '®' | '™' | '§' | '±')
}

fn is_emoji(c: char) -> bool {
    matches!(c as u32, 0x1F000..=0x1FAFF | 0x200D | 0xE0020..=0xE007F) || is_bmp_emoji(c)
}

fn is_symbol(c: char) -> bool {
    matches!(
        c as u32,
        0x20A0..=0x20FF
            | 0x2100..=0x218F
            | 0x2190..=0x27BF
            | 0xE000..=0xF8FF
            | 0xF0000..=0xFFFFD
            | 0x100000..=0x10FFFD
    )
}

/// Classes `text`, trimmed. White space inside it makes punctuation or emoji text (`! ?` and
/// `😀 😀` are tested, `!!` and `—…` are not) but leaves symbols symbols (`→ →`: `nonBmp`).
pub fn classify(text: &str) -> TextClass {
    let (mut any, mut emoji, mut symbol, mut other) = (false, false, false, false);
    let mut space = false;
    for c in text.trim().chars() {
        any = true;
        if c.is_whitespace() {
            space = true;
            continue;
        }
        if is_ascii_punct(c) {
            continue;
        }
        if is_emoji(c) {
            emoji = true;
        } else if is_symbol(c) {
            symbol = true;
        } else {
            other = true;
        }
    }
    match (any, other, symbol, emoji) {
        (false, ..) => TextClass::Empty,
        (_, true, ..) => TextClass::Text,
        (_, false, true, _) => TextClass::Symbols,
        _ if space => TextClass::Text,
        _ => TextClass::NotText,
    }
}

/// The number of characters (code points) of `text` once trimmed and with white space runs
/// collapsed to one space: `"a b"` is 3, `"x"` is 1.
pub fn visible_length(text: &str) -> usize {
    let mut n = 0;
    let mut gap = false;
    for c in text.trim().chars() {
        if c.is_whitespace() {
            gap = true;
            continue;
        }
        n += usize::from(gap) + 1;
        gap = false;
    }
    n
}

/// The element's own text: its flattened text-node children, joined.
pub fn own_text(page: &Page<'_>, n: NodeId) -> String {
    let snap = page.snapshot();
    let mut s = String::new();
    for c in snap.children(n).filter(|&c| !snap.is_element(c)) {
        s.push_str(snap.text(c));
    }
    s
}

/// True when the element directly owns a text node with something other than white space.
pub fn owns_text(page: &Page<'_>, n: NodeId) -> bool {
    let snap = page.snapshot();
    snap.children(n)
        .filter(|&c| !snap.is_element(c))
        .any(|c| !snap.text(c).trim().is_empty())
}
