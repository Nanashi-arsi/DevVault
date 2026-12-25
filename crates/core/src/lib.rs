//! Dev Vault core library.
//!
//! Phase 0 skeleton: domain types, repository traits, use cases, and a
//! Markdown parser are provided as empty stubs. No behavior is implemented
//! yet; these modules only fix the shape of the API so the Tauri backend
//! and UI can be built against them.

pub mod domain;
pub mod markdown;
pub mod repositories;
pub mod use_cases;

pub use domain::{Card, CardKind, CardType, Tag};
