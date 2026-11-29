//! Facts shared by many rules, computed lazily from the Page and memoised in FactCache
//! (docs/design/08-core-contract.md 8.4). Each fact module adds its cache fields here.

pub mod visibility;

use alloc::vec::Vec;
use core::cell::OnceCell;

/// Per-node memo slots for facts. A slot is filled only by a successful computation.
pub struct FactCache {
    pub(crate) excluded: Vec<OnceCell<bool>>,
    pub(crate) on_screen: Vec<OnceCell<bool>>,
}

impl FactCache {
    pub(crate) fn new(n: usize) -> Self {
        Self {
            excluded: (0..n).map(|_| OnceCell::new()).collect(),
            on_screen: (0..n).map(|_| OnceCell::new()).collect(),
        }
    }
}
