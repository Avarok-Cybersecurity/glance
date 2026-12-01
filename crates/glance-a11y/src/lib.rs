//! glance-a11y: accessibility rules evaluated over a snapshot of a page.
//! Pure: every page fact arrives through the snapshot or the `Host` trait.
#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;

pub mod aria;
pub mod css;
pub mod engine;
pub mod facts;
pub mod generated;
pub mod geometry;
pub mod host;
pub mod lang;
pub mod page;
mod page_style;
pub mod results;
pub mod rules;
pub mod select;
pub mod snapshot;
pub mod style;

pub use engine::{EngineError, RunOptions, run};
