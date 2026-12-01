//! The interned string table: every tag, attribute name and value and text datum, once.

use alloc::string::String;
use alloc::vec::Vec;

use super::decode::{DecodeError, Reader};

/// Strings addressed by id; id `i` spans `offsets[i]..offsets[i + 1]` of `text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringTable {
    text: String,
    offsets: Vec<u32>,
}

impl StringTable {
    /// Builds the table from owned strings (recorded fixtures, test builders).
    pub fn from_strings<S: AsRef<str>>(strings: &[S]) -> Result<Self, DecodeError> {
        let mut text = String::new();
        let mut offsets = Vec::with_capacity(strings.len() + 1);
        offsets.push(0);
        for s in strings {
            text.push_str(s.as_ref());
            offsets.push(u32::try_from(text.len()).map_err(|_| DecodeError::Strings)?);
        }
        Ok(Self { text, offsets })
    }

    /// Reads `count`, `count + 1` offsets, then the UTF-8 bytes.
    pub fn decode(r: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let count = r.u32()? as usize;
        let offsets = r.u32s(count + 1)?;
        if offsets.first() != Some(&0) || offsets.windows(2).any(|w| w[0] > w[1]) {
            return Err(DecodeError::Strings);
        }
        let len = *offsets.last().ok_or(DecodeError::Strings)? as usize;
        let bytes = r.take(len)?;
        let text = core::str::from_utf8(bytes).map_err(|_| DecodeError::Strings)?;
        if offsets.iter().any(|&o| !text.is_char_boundary(o as usize)) {
            return Err(DecodeError::Strings);
        }
        Ok(Self {
            text: String::from(text),
            offsets,
        })
    }

    pub fn len(&self) -> usize {
        self.offsets.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The string with this id. Ids are validated when the snapshot is built.
    pub fn get(&self, id: u32) -> &str {
        let i = id as usize;
        &self.text[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }

    /// Whether the string with this id is `s`: compares bytes, so the hot lookups (tag and
    /// attribute-name tests) skip the char-boundary checks a `&str` slice makes.
    pub fn is(&self, id: u32, s: &str) -> bool {
        let i = id as usize;
        let (a, b) = (self.offsets[i] as usize, self.offsets[i + 1] as usize);
        b - a == s.len() && &self.text.as_bytes()[a..b] == s.as_bytes()
    }

    /// The id of `s`, if interned.
    pub fn find(&self, s: &str) -> Option<u32> {
        (0..self.len())
            .find(|&i| self.get(i as u32) == s)
            .map(|i| i as u32)
    }
}
