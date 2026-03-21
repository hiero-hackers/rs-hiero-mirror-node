//! NFT data from the mirror node.

use serde::Deserialize;

/// A single NFT instance.
#[derive(Debug, Clone, Deserialize)]
pub struct Nft {
    /// Owner account ID (named `account_id` in the REST API).
    pub account_id: Option<String>,
    /// When the NFT was minted.
    pub created_timestamp: Option<String>,
    /// Delegating spender account, if any.
    pub delegating_spender: Option<String>,
    /// Whether the NFT or its token has been deleted.
    pub deleted: Option<bool>,
    /// Base64-encoded NFT metadata.
    pub metadata: Option<String>,
    /// Last modification timestamp.
    pub modified_timestamp: Option<String>,
    /// Serial number within the token type.
    pub serial_number: Option<i64>,
    /// Approved spender account, if any.
    pub spender: Option<String>,
    /// Parent token ID.
    pub token_id: Option<String>,
}
