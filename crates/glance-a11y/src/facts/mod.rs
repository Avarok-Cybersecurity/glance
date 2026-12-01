//! Facts shared by many rules (docs/design/08-core-contract.md 8.4), computed lazily from the
//! Page and memoised in its FactCache. Each module implements one concepts-*.md file.

pub mod at;
pub mod boxes;
pub(crate) mod cache;
pub mod data_table;
pub mod focus;
pub mod id_refs;
pub mod ids;
pub mod images;
pub mod labels;
pub mod lang;
pub mod name;
pub mod owns;
mod role_context;
pub mod roles;
pub mod table_cells;
pub mod tables;
pub mod target_covers;
pub mod target_inline;
pub mod target_paint;
pub mod target_pairs;
pub mod targets;
pub mod text_boxes;
pub mod visibility;
pub mod visible_text;

pub use cache::FactCache;
