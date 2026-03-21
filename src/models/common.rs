//! Shared types used across multiple mirror node responses.

use serde::Deserialize;

/// A cryptographic key as returned by the mirror node.
#[derive(Debug, Clone, Deserialize)]
pub struct Key {
    /// Key encoding type (e.g. `"ProtobufEncoded"`, `"ED25519"`).
    #[serde(rename = "_type")]
    pub key_type: Option<String>,
    /// Hex-encoded key bytes.
    pub key: Option<String>,
}

/// A timestamp range with `from` and `to` bounds.
#[derive(Debug, Clone, Deserialize)]
pub struct TimestampRange {
    /// Lower bound (inclusive).
    pub from: Option<String>,
    /// Upper bound (exclusive).
    pub to: Option<String>,
}

/// Pagination links returned by list endpoints.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Links {
    /// Relative path to the next page, or `None` on the last page.
    pub next: Option<String>,
}
