// The Rust view of schema/styles.json: the keyword enums and the StyleRow (used by
// scripts/gen-schema.mjs).
import { pascal, rustStr } from './gen-util.mjs';

export function rustStyles(styles, rsBanner) {
  const enums = new Map();
  for (const p of styles.properties) {
    if (p.parse === 'keyword' && !enums.has(p.enum)) enums.set(p.enum, p);
  }
  const enumSrc = [...enums.values()].map((p) => {
    const variants = p.keywords.map((k) => `    /// \`${k}\`\n    ${pascal(k)},`);
    if (p.open) variants.push('    /// any value this table does not list');
    if (p.open) variants.push('    Other,');
    variants.push('    /// no computed value: the element has no computed style (StyleRow::uncomputed)');
    variants.push('    Uncomputed,');
    const arms = p.keywords.map((k) => `${rustStr(k)} => Ok(Self::${pascal(k)}),`);
    arms.push(p.open ? '_ => Ok(Self::Other),' : '_ => Err(StyleParseError::Keyword(property)),');
    return `/// Values of ${p.enum} (${p.open ? 'open list' : 'closed list'}).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ${p.enum} {
${variants.join('\n')}
}

impl ${p.enum} {
    /// Parses a computed value of \`property\`.
    pub fn parse(${p.open ? '_property' : 'property'}: &'static str, v: &str) -> Result<Self, StyleParseError> {
        match v { ${arms.join(' ')} }
    }
}`;
  });
  const TYPE = { number: 'f64', string: 'String' };
  const fields = styles.properties.map((p) => {
    const ty = p.parse === 'keyword' ? p.enum : TYPE[p.parse];
    return `    /// computed \`${p.name}\`\n    pub ${p.field}: ${ty},`;
  });
  const parses = styles.properties.map((p, i) => {
    const v = `values[${i}]`;
    if (p.parse === 'keyword') return `${p.field}: ${p.enum}::parse(${rustStr(p.name)}, ${v})?,`;
    if (p.parse === 'number') return `${p.field}: parse_number(${rustStr(p.name)}, ${v})?,`;
    return `${p.field}: String::from(${v}),`;
  });
  const UNCOMPUTED = { number: 'f64::NAN', string: 'String::new()' };
  const unset = styles.properties.map((p) => {
    const v = p.parse === 'keyword' ? `${p.enum}::Uncomputed` : UNCOMPUTED[p.parse];
    return `${p.field}: ${v},`;
  });
  const names = styles.properties.map((p) => rustStr(p.name));
  // The keyword enums live in their own file so that neither file outgrows the line limit.
  const keywords = `${rsBanner}
use crate::style::StyleParseError;

${enumSrc.join('\n\n')}
`;
  const row = `${rsBanner}
use alloc::string::String;

use super::style_keywords::*;
use crate::style::{StyleParseError, parse_number};

/// The properties of a StyleRow, in transfer order.
pub const STYLE_PROPERTIES: [&str; ${names.length}] = [${names.join(', ')}];

/// One element's (or pseudo-element's) computed values for the properties in schema/styles.json.
#[derive(Debug, Clone, PartialEq)]
pub struct StyleRow {
${fields.join('\n')}
}

impl StyleRow {
    /// Parses the values in STYLE_PROPERTIES order. Every value empty is the explicit
    /// "no computed style" row (docs/spec/concepts-visibility.md); one empty value among
    /// computed ones is parsed, and so rejected, like any other.
    pub fn parse(values: &[&str]) -> Result<Self, StyleParseError> {
        if values.len() != STYLE_PROPERTIES.len() {
            return Err(StyleParseError::Count(values.len()));
        }
        if values.iter().all(|v| v.is_empty()) {
            return Ok(Self::uncomputed());
        }
        Ok(Self { ${parses.join(' ')} })
    }

    /// The row of an element Chrome computes no style for (every property reads ""): keyword
    /// fields are \`Uncomputed\`, numbers NaN (so no comparison holds), strings empty.
    pub fn uncomputed() -> Self {
        Self { ${unset.join(' ')} }
    }
}
`;
  return { keywords, row };
}
