// The Rust view of schema/styles.json's groups (used by scripts/gen-schema.mjs): StyleGroup, one
// struct per group, the group a full StyleRow holds, and the per-group getters of page::Style.
// The host reads a group only when the core first asks for one of its properties.
import { pascal, rustStr } from './gen-util.mjs';

const TYPE = { number: 'f64', string: 'String' };
const UNCOMPUTED = { number: 'f64::NAN', string: 'String::new()' };

const typeOf = (p) => (p.parse === 'keyword' ? p.enum : TYPE[p.parse]);
const unsetOf = (p) => (p.parse === 'keyword' ? `${p.enum}::Uncomputed` : UNCOMPUTED[p.parse]);

function parseOf(p, v) {
  if (p.parse === 'keyword') return `${p.enum}::parse(${rustStr(p.name)}, ${v})?`;
  if (p.parse === 'number') return `parse_number(${rustStr(p.name)}, ${v})?`;
  return `String::from(${v})`;
}

export function rustStyleGroups(styles, rsBanner) {
  const groups = styles.groups.map((g) => {
    const props = styles.properties.filter((p) => p.group === g.name);
    if (props.length === 0) throw new Error(`styles.json: group ${g.name} has no properties`);
    return { ...g, variant: pascal(g.name), struct: `${pascal(g.name)}Values`, props };
  });
  const known = new Set(groups.map((g) => g.name));
  for (const p of styles.properties) {
    if (!known.has(p.group)) throw new Error(`styles.json: ${p.name} is in unknown group ${p.group}`);
  }
  const imports = (g) => [
    g.props.some((p) => p.parse === 'string') ? 'use alloc::string::String;\n' : '',
    g.props.some((p) => p.parse === 'keyword') ? 'use crate::generated::style_keywords::*;' : '',
    `use crate::style::${g.props.some((p) => p.parse === 'number') ? '{StyleParseError, parse_number}' : 'StyleParseError'};`,
  ].filter((l) => l !== '').join('\n');
  const structs = groups.map((g) => `${rsBanner}
${imports(g)}

/// The ${g.name} group: ${g.doc}.
#[derive(Debug, Clone, PartialEq)]
pub struct ${g.struct} {
${g.props.map((p) => `    /// computed \`${p.name}\`\n    pub ${p.field}: ${typeOf(p)},`).join('\n')}
}

impl ${g.struct} {
    /// Parses the group's values in StyleGroup::properties order; every value empty is the
    /// group of an element with no computed style (StyleRow::parse).
    pub fn parse(values: &[&str]) -> Result<Self, StyleParseError> {
        if values.len() != ${g.props.length} {
            return Err(StyleParseError::Count(values.len()));
        }
        if values.iter().all(|v| v.is_empty()) {
            return Ok(Self::uncomputed());
        }
        Ok(Self { ${g.props.map((p, i) => `${p.field}: ${parseOf(p, `values[${i}]`)},`).join(' ')} })
    }

    /// The group of an element Chrome computes no style for (StyleRow::uncomputed).
    pub fn uncomputed() -> Self {
        Self { ${g.props.map((p) => `${p.field}: ${unsetOf(p)},`).join(' ')} }
    }
}`);
  const main = `${rsBanner}
${groups.map((g) => `mod ${g.name};`).join('\n')}
mod access;
mod read;

${groups.map((g) => `pub use ${g.name}::${g.struct};`).join('\n')}
use crate::generated::style_row::StyleRow;
use crate::style::StyleParseError;

/// The groups the host reads computed style in (schema/styles.json).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleGroup {
${groups.map((g) => `    /// ${g.doc}\n    ${g.variant},`).join('\n')}
}

impl StyleGroup {
    pub const ALL: [StyleGroup; ${groups.length}] = [${groups.map((g) => `Self::${g.variant}`).join(', ')}];

    /// The group's index, as the host is sent it.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The group's properties, in the order the host sends their values.
    pub fn properties(self) -> &'static [&'static str] {
        match self { ${groups.map((g) => `Self::${g.variant} => &[${g.props.map((p) => rustStr(p.name)).join(', ')}],`).join(' ')} }
    }
}

/// One group's computed values, as the host returns them.
#[derive(Debug, Clone, PartialEq)]
pub enum GroupStyle {
${groups.map((g) => `    ${g.variant}(${g.struct}),`).join('\n')}
}

impl GroupStyle {
    /// Parses \`group\`'s values.
    pub fn parse(group: StyleGroup, values: &[&str]) -> Result<Self, StyleParseError> {
        Ok(match group { ${groups.map((g) => `StyleGroup::${g.variant} => Self::${g.variant}(${g.struct}::parse(values)?),`).join(' ')} })
    }
}

impl StyleRow {
    /// The values of one group of this row.
    pub fn group(&self, group: StyleGroup) -> GroupStyle {
        match group { ${groups.map((g) => `StyleGroup::${g.variant} => GroupStyle::${g.variant}(${g.struct} { ${g.props.map((p) => `${p.field}: self.${p.field}${p.parse === 'string' ? '.clone()' : ''},`).join(' ')} }),`).join(' ')} }
    }
}
`;
  const read = `${rsBanner}
use super::{GroupStyle, StyleGroup, ${groups.map((g) => g.struct).join(', ')}};
use crate::host::HostError;
use crate::page::Style;

/// Each group of a Style, read from the host on first use (page_style.rs).
impl<'p, 'a> Style<'p, 'a> {
${groups.map((g) => `    /// The ${g.name} group (read from the host on first use).
    pub(super) fn group_${g.name}(&self) -> Result<&'p ${g.struct}, HostError> {
        match self.group(StyleGroup::${g.variant})? {
            GroupStyle::${g.variant}(s) => Ok(s),
            _ => Err(HostError::new("styles", "the host answered with another group")),
        }
    }`).join('\n\n')}
}
`;
  const access = `${rsBanner}
use alloc::string::String;

use crate::generated::style_keywords::*;
use crate::host::HostError;
use crate::page::Style;

/// One getter per property: callers never name a group, so regrouping (schema/styles.json)
/// changes what the host reads together and nothing else.
impl<'p, 'a> Style<'p, 'a> {
${groups.flatMap((g) => g.props.map((p) => p.parse === 'string'
    ? `    /// computed \`${p.name}\`\n    pub fn ${p.field}(&self) -> Result<&'p String, HostError> {\n        Ok(&self.group_${g.name}()?.${p.field})\n    }`
    : `    /// computed \`${p.name}\`\n    pub fn ${p.field}(&self) -> Result<${typeOf(p)}, HostError> {\n        Ok(self.group_${g.name}()?.${p.field})\n    }`)).join('\n\n')}
}
`;
  return { main, access, read, structs: groups.map((g, i) => ({ name: g.name, src: structs[i] })) };
}
