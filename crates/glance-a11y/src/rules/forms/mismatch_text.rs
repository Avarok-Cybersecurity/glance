//! Text normalisation for label-content-name-mismatch: text in parentheses is dropped, letters
//! are case-folded with precomposed Latin letters folded to their base letters, and every other
//! character that is not a letter or digit (punctuation, symbols, format and combining marks)
//! separates words (black-box: conformance/cases/label-content-name-mismatch/40-separators.html). Full-width folding is a separate step: the
//! rule treats a match that needs it as one to review.

use alloc::string::String;
use alloc::vec::Vec;

/// Base letters of U+00C0..=U+00FF and U+0100..=U+017F; `.` where the letter has none.
const LATIN1: &[u8; 64] = b"AAAAAA.CEEEEIIII.NOOOOO..UUUUY..aaaaaa.ceeeeiiii.nooooo..uuuuy.y";
const EXTENDED_A: &[u8; 128] = b"AaAaAaCcCcCcCcDd..EeEeEeEeEeGgGgGgGgHh..IiIiIiIiI...JjKk.LlLlLl....NnNnNn...OoOoOo..RrRrRrSsSsSsSsTtTt..UuUuUuUuUuUuWwYyYZzZzZz.";

/// The base letter of a precomposed Latin letter, or the character itself.
fn base_letter(c: char) -> char {
    let code = c as u32;
    let table_char = match code {
        0xC0..=0xFF => LATIN1[(code - 0xC0) as usize],
        0x100..=0x17F => EXTENDED_A[(code - 0x100) as usize],
        _ => b'.',
    };
    if table_char == b'.' {
        c
    } else {
        char::from(table_char)
    }
}

/// Full-width ASCII and the ideographic space become their ASCII forms.
fn half_width_char(c: char) -> char {
    match c as u32 {
        code @ 0xFF01..=0xFF5E => char::from_u32(code - 0xFEE0).unwrap_or(c),
        0x3000 => ' ',
        _ => c,
    }
}

/// `s` with full-width forms folded ([`words`] keeps them apart from ASCII).
pub(crate) fn half_width(s: &str) -> String {
    s.chars().map(half_width_char).collect()
}

/// `s` without the text inside parentheses (nesting followed), parentheses included.
pub(crate) fn without_parentheses(s: &str) -> String {
    let mut depth = 0usize;
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// The words of `s` after folding, split at every character that is not a letter or digit.
pub(crate) fn words(s: &str) -> Vec<String> {
    let mut folded = String::with_capacity(s.len());
    for c in s.chars().map(base_letter) {
        if c.is_alphanumeric() {
            folded.extend(c.to_lowercase());
        } else {
            folded.push(' ');
        }
    }
    folded
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// `needle` occurs in `hay` as a contiguous run of whole words, in order.
pub(crate) fn contains_words(hay: &[String], needle: &[String]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_and_matches() {
        assert_eq!(words("SAVE, file"), ["save", "file"]);
        assert_eq!(words("Caf\u{e9}"), words("Cafe"));
        assert_eq!(words(&half_width("\u{ff21}\u{ff22}")), ["ab"]);
        assert_ne!(words("\u{ff21}"), words("A"));
        assert_eq!(without_parentheses("Buy now (2 (x) left)"), "Buy now ");
        assert!(contains_words(
            &words("Download the report"),
            &words("report")
        ));
        assert!(!contains_words(&words("file save"), &words("save file")));
        assert!(!contains_words(&words("Saved"), &words("Save")));
        assert!(words("\u{2192}").is_empty());
        assert_eq!(words("ab-cd\u{ad}ef\u{300}gh"), ["ab", "cd", "ef", "gh"]);
        assert!(words("\u{e001}").is_empty());
        assert_eq!(base_letter('\u{17d}'), 'Z');
        assert_eq!(base_letter('\u{142}'), '\u{142}');
    }
}
