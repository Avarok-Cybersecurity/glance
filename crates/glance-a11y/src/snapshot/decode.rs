//! Little-endian reader over the collector's snapshot buffer.

use alloc::vec::Vec;
use core::fmt;

/// Why a snapshot buffer was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// The buffer ended before `needed` more bytes could be read.
    Truncated { needed: usize },
    /// The magic bytes or the version did not match schema/snapshot.json.
    Header,
    /// Bytes were left over after the last column.
    Trailing(usize),
    /// A table's columns have different lengths.
    Ragged(&'static str),
    /// The string table is not valid UTF-8 or its offsets are out of order.
    Strings,
    /// A reference to another row or string is out of range.
    Dangling(&'static str),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated { needed } => {
                write!(f, "snapshot truncated: {needed} more bytes needed")
            }
            Self::Header => f.write_str("snapshot header does not match the schema"),
            Self::Trailing(n) => write!(f, "snapshot has {n} trailing bytes"),
            Self::Ragged(t) => write!(f, "snapshot table {t} has columns of different lengths"),
            Self::Strings => f.write_str("snapshot string table is malformed"),
            Self::Dangling(what) => write!(f, "snapshot reference out of range: {what}"),
        }
    }
}

/// Sequential reader; every read checks the remaining length.
pub struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or(DecodeError::Truncated { needed: n })?;
        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or(DecodeError::Truncated {
                needed: end - self.bytes.len().min(end),
            })?;
        self.pos = end;
        Ok(slice)
    }

    pub fn u32(&mut self) -> Result<u32, DecodeError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn u8s(&mut self, n: usize) -> Result<Vec<u8>, DecodeError> {
        Ok(self.take(n)?.to_vec())
    }

    pub fn u32s(&mut self, n: usize) -> Result<Vec<u32>, DecodeError> {
        let b = self.take(
            n.checked_mul(4)
                .ok_or(DecodeError::Truncated { needed: n })?,
        )?;
        Ok(b.as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect())
    }

    pub fn i32s(&mut self, n: usize) -> Result<Vec<i32>, DecodeError> {
        let b = self.take(
            n.checked_mul(4)
                .ok_or(DecodeError::Truncated { needed: n })?,
        )?;
        Ok(b.as_chunks::<4>()
            .0
            .iter()
            .map(|c| i32::from_le_bytes(*c))
            .collect())
    }

    /// Fails unless every byte was consumed.
    pub fn finish(self) -> Result<(), DecodeError> {
        match self.bytes.len() - self.pos {
            0 => Ok(()),
            n => Err(DecodeError::Trailing(n)),
        }
    }
}
