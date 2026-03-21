//! Error types for mirror node operations.

use thiserror::Error;

/// All errors returned by the mirror node client.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MirrorNodeError {
    /// An HTTP transport error from `reqwest`.
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// JSON deserialization failed.
    #[error("JSON deserialization failed: {0}")]
    Json(#[from] serde_json::Error),

    /// The requested entity was not found (HTTP 404).
    #[error("entity not found")]
    NotFound,

    /// An entity ID string could not be parsed.
    #[error("invalid entity ID: {0}")]
    InvalidId(String),

    /// The mirror node returned a non-success, non-404 status.
    #[error("API error (status {status}): {message}")]
    Api {
        /// HTTP status code.
        status: u16,
        /// Response body or error message.
        message: String,
    },
}

/// Convenience alias used throughout this crate.
pub type Result<T> = std::result::Result<T, MirrorNodeError>;
