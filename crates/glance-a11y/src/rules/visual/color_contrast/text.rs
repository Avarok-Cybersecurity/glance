//! The text color-contrast judges: an element's own text nodes, or a form control's shown value,
//! and how its characters are classed (docs/spec/rules-visual-color-contrast-1.md § Applicability
//! item 4, -3.md § Text length and Unicode).
//!
//! The classes are glance's reading of the observed cases, not a Unicode property table:
//! ASCII punctuation alone is not text (`!?`); emoji alone is not text (😀); symbol blocks and
//! private use alone are "symbols" (`→`, `★★★`, `∑∫`, U+E000: `nonBmp`); general punctuation
//! such as `—` and `…` counts as text (#u-mixed).

use alloc::string::String;

use crate::page::Page;
use crate::snapshot::NodeId;

/// What a run of text is made of, once white space is removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextClass {
    /// Nothing but white space.
    Empty,
    /// Only ASCII punctuation, or only emoji (with or without punctuation): not tested.
    NotText,
    /// Only symbol or private-use characters (punctuation allowed): `nonBmp`.
    Symbols,
    /// Anything else.
    Text,
}

fn is_ascii_punct(c: char) -> bool {
    c.is_ascii_punctuation()
}

fn is_emoji(c: char) -> bool {
    matches!(c as u32, 0x1F000..=0x1FAFF | 0xFE0F | 0x200D | 0xE0020..=0xE007F)
}

fn is_symbol(c: char) -> bool {
    matches!(
        c as u32,
        0x2190..=0x2BFF | 0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x100000..=0x10FFFD
    )
}

/// Classes `text` (white space ignored).
pub fn classify(text: &str) -> TextClass {
    let (mut any, mut emoji, mut symbol, mut other) = (false, false, false, false);
    for c in text.chars().filter(|c| !c.is_whitespace()) {
        any = true;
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
