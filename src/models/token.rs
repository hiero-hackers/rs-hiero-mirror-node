//! Token information from the mirror node.

use serde::Deserialize;

use super::common::Key;
use super::fees::CustomFees;

/// Full token details returned by `GET /api/v1/tokens/{id}`.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenInfo {
    /// Token ID in `shard.realm.num` format.
    pub token_id: Option<String>,
    /// `"FUNGIBLE_COMMON"` or `"NON_FUNGIBLE_UNIQUE"`.
    #[serde(rename = "type")]
    pub token_type: Option<String>,
    /// Human-readable token name.
    pub name: Option<String>,
    /// Token ticker symbol.
    pub symbol: Option<String>,
    /// Memo attached to the token.
    pub memo: Option<String>,
    /// Number of decimal places (string from `/tokens/{id}`, integer elsewhere).
    pub decimals: Option<serde_json::Value>,
    /// Base64-encoded token metadata.
    pub metadata: Option<String>,
    /// Consensus timestamp when the token was created.
    pub created_timestamp: Option<String>,
    /// Consensus timestamp of the last modification.
    pub modified_timestamp: Option<String>,
    /// Expiry timestamp (may be a string or integer depending on the token).
    pub expiry_timestamp: Option<serde_json::Value>,
    /// `"INFINITE"` or `"FINITE"`.
    pub supply_type: Option<String>,
    /// Initial supply as a decimal string.
    pub initial_supply: Option<String>,
    /// Current total supply as a decimal string.
    pub total_supply: Option<String>,
    /// Maximum supply as a decimal string.
    pub max_supply: Option<String>,
    /// Treasury account ID.
    pub treasury_account_id: Option<String>,
    /// Whether the token has been deleted.
    pub deleted: Option<bool>,
    /// Custom fee schedule.
    pub custom_fees: Option<CustomFees>,
    /// Admin key.
    pub admin_key: Option<Key>,
    /// Freeze key.
    pub freeze_key: Option<Key>,
    /// KYC key.
    pub kyc_key: Option<Key>,
    /// Supply key.
    pub supply_key: Option<Key>,
    /// Wipe key.
    pub wipe_key: Option<Key>,
    /// Fee schedule key.
    pub fee_schedule_key: Option<Key>,
    /// Pause key.
    pub pause_key: Option<Key>,
    /// Metadata key.
    pub metadata_key: Option<Key>,
}

/// Token relationship returned by `GET /api/v1/accounts/{id}/tokens`.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenRelationship {
    /// Token ID.
    pub token_id: Option<String>,
    /// Account's token balance.
    pub balance: Option<i64>,
    /// Token decimal places.
    pub decimals: Option<i64>,
    /// Freeze status (`"FROZEN"`, `"UNFROZEN"`, or `"NOT_APPLICABLE"`).
    pub freeze_status: Option<String>,
    /// KYC status.
    pub kyc_status: Option<String>,
    /// Whether the association was automatic.
    pub automatic_association: Option<bool>,
    /// When the relationship was created.
    pub created_timestamp: Option<String>,
}
