//! Smart contract data from the mirror node.

use serde::Deserialize;

use super::common::{Key, TimestampRange};

/// Contract information from the mirror node.
#[derive(Debug, Clone, Deserialize)]
pub struct Contract {
    /// Contract ID.
    pub contract_id: Option<String>,
    /// Admin key.
    pub admin_key: Option<Key>,
    /// Auto-renew payer account.
    pub auto_renew_account: Option<String>,
    /// Auto-renew period in seconds.
    pub auto_renew_period: Option<i64>,
    /// When the contract was created.
    pub created_timestamp: Option<String>,
    /// Whether the contract has been deleted.
    pub deleted: Option<bool>,
    /// EVM-compatible address.
    pub evm_address: Option<String>,
    /// Expiration timestamp.
    pub expiration_timestamp: Option<String>,
    /// File ID containing the contract bytecode.
    pub file_id: Option<String>,
    /// Maximum automatic token associations.
    pub max_automatic_token_associations: Option<i32>,
    /// Contract memo.
    pub memo: Option<String>,
    /// Contract nonce.
    pub nonce: Option<i64>,
    /// Obtainer account on deletion.
    pub obtainer_id: Option<String>,
    /// Whether the contract was permanently removed.
    pub permanent_removal: Option<bool>,
    /// Proxy staking account.
    pub proxy_account_id: Option<String>,
    /// Validity timestamp range.
    pub timestamp: Option<TimestampRange>,
    /// Hex-encoded deployment bytecode (single-entity response only).
    pub bytecode: Option<String>,
    /// Hex-encoded runtime bytecode (single-entity response only).
    pub runtime_bytecode: Option<String>,
}
