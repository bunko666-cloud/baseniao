//! 八色鳥 (baseniao-core) 0.2.0 — Pure-Rust Charting, Image Privacy & QR/Barcode Engine.
//!
//! Zero PostgreSQL or C dependencies. Shared identically by `baseniao-pg` (PG 19 pgrx)
//! and `baseniao-cli` (standalone multi-core batch binary).

pub mod charts;
pub mod codes;
pub mod imaging;
pub mod render;
pub mod svg;
pub mod themes;

pub use themes::{ParamError, Result};
