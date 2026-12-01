//! Typed computed style. The row type and keyword enums are generated from schema/styles.json;
//! this module holds the value parsers they call.

use core::fmt;

pub use crate::generated::style_groups::*;
pub use crate::generated::style_keywords::*;
pub use crate::generated::style_row::*;

/// A computed value did not parse as its schema type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StyleParseError {
    /// A closed keyword list did not contain the value of this property.
    Keyword(&'static str),
    /// A `<number>` property held something else.
    Number(&'static str),
    /// The host sent this many values instead of one per schema property.
    Count(usize),
}

impl fmt::Display for StyleParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keyword(p) => write!(f, "unexpected keyword for computed {p}"),
            Self::Number(p) => write!(f, "computed {p} is not a number"),
            Self::Count(n) => write!(f, "expected one value per style property, got {n}"),
        }
    }
}

/// Parses a computed `<number>` (computed values are already resolved to plain numbers).
pub fn parse_number(property: &'static str, v: &str) -> Result<f64, StyleParseError> {
    v.trim()
        .parse::<f64>()
        .map_err(|_| StyleParseError::Number(property))
}
