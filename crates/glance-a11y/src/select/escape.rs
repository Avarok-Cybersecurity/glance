//! Serialisation of identifiers and strings for CSS selectors (CSSOM, "serialize an
//! identifier" and "serialize a string"), the behaviour of `CSS.escape`.

use alloc::string::String;
use core::fmt::Write;

fn hex(out: &mut String, c: char) {
    // Writing into a String never fails.
    let _ = write!(out, "\\{:x} ", c as u32);
}

/// `CSS.escape(s)`.
pub fn ident(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: alloc::vec::Vec<char> = s.chars().collect();
    let first_is_dash = chars.first() == Some(&'-');
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '\0' => out.push('\u{FFFD}'),
            '\u{1}'..='\u{1f}' | '\u{7f}' => hex(&mut out, c),
            '0'..='9' if i == 0 || (i == 1 && first_is_dash) => hex(&mut out, c),
            '-' if i == 0 && chars.len() == 1 => out.push_str("\\-"),
            c if c as u32 >= 0x80 || c == '-' || c == '_' || c.is_ascii_alphanumeric() => {
                out.push(c)
            }
            c => {
                out.push('\\');
                out.push(c);
            }
        }
    }
    out
}

/// A double-quoted CSS string.
pub fn string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\0' => out.push('\u{FFFD}'),
            '\u{1}'..='\u{1f}' | '\u{7f}' => hex(&mut out, c),
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_like_css_escape() {
        assert_eq!(ident("a b"), "a\\ b");
        assert_eq!(ident("1num"), "\\31 num");
        assert_eq!(ident("x:y"), "x\\:y");
        assert_eq!(ident("q'x"), "q\\'x");
        assert_eq!(ident("-"), "\\-");
        assert_eq!(ident("-1a"), "-\\31 a");
        assert_eq!(string("a\"b"), "\"a\\\"b\"");
    }
}
