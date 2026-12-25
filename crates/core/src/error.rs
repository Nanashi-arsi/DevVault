//! Error type shared by repositories and use cases.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// Input rejected by domain rules or by a storage constraint.
    Validation(String),
    /// Requested record does not exist.
    NotFound(String),
    /// Unexpected storage failure.
    Storage(String),
    /// The passphrase does not open the database, or the file is not an encrypted database.
    InvalidKey,
}

pub type CoreResult<T> = Result<T, CoreError>;

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::Validation(m) => write!(f, "validation error: {m}"),
            CoreError::NotFound(m) => write!(f, "not found: {m}"),
            CoreError::Storage(m) => write!(f, "storage error: {m}"),
            CoreError::InvalidKey => write!(f, "invalid passphrase or not an encrypted database"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<rusqlite::Error> for CoreError {
    fn from(err: rusqlite::Error) -> Self {
        match &err {
            rusqlite::Error::SqliteFailure(code, msg)
                if code.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                CoreError::Validation(msg.clone().unwrap_or_else(|| err.to_string()))
            }
            _ => CoreError::Storage(err.to_string()),
        }
    }
}
