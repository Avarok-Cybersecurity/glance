//! glance-a11y: accessibility rules evaluated over a snapshot of a page.
//! Pure: every page fact arrives through the snapshot or the `Host` trait.
#![no_std]
extern crate alloc;

pub mod aria;
pub mod css;
pub mod lang;
