//! Dev Vault core library: domain types, repositories, use cases, and SQLite storage.

pub mod domain;
pub mod error;
pub mod heuristics;
pub mod markdown;
pub mod repositories;
pub mod sqlite;
pub mod transfer;
pub mod use_cases;

pub use domain::{Card, CardFilter, CardKind, Tag};
pub use error::{CoreError, CoreResult};
