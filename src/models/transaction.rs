//! Transaction data from the mirror node.

use serde::Deserialize;

/// Full transaction details from the mirror node.
#[derive(Debug, Clone, Deserialize)]
pub struct TransactionInfo {
    /// Transaction ID string.
    pub transaction_id: Option<String>,
    /// Base64-encoded transaction hash.
    pub transaction_hash: Option<String>,
    /// Base64-encoded transaction bytes.
    pub bytes: Option<String>,
    /// Fee charged in tinybars.
    pub charged_tx_fee: Option<i64>,
    /// Consensus timestamp.
    pub consensus_timestamp: Option<String>,
    /// Affected entity ID.
    pub entity_id: Option<String>,
    /// Maximum fee the payer was willing to pay (decimal string).
    pub max_fee: Option<String>,
    /// Base64-encoded memo.
    pub memo_base64: Option<String>,
    /// Transaction type protocol name (e.g. `"CRYPTOTRANSFER"`).
    pub name: Option<String>,
    /// NFT transfers in this transaction.
    pub nft_transfers: Option<Vec<NftTransferJson>>,
    /// Consensus node that processed the transaction.
    pub node: Option<String>,
    /// Transaction nonce.
    pub nonce: Option<i32>,
    /// Parent transaction timestamp for child transactions.
    pub parent_consensus_timestamp: Option<String>,
    /// Result string (e.g. `"SUCCESS"`).
    pub result: Option<String>,
    /// Whether this was a scheduled transaction.
    pub scheduled: Option<bool>,
    /// Staking reward transfers.
    pub staking_reward_transfers: Option<Vec<StakingRewardTransfer>>,
    /// Fungible token transfers.
    pub token_transfers: Option<Vec<TokenTransferJson>>,
    /// HBAR transfers.
    pub transfers: Option<Vec<TransferJson>>,
    /// Valid duration in seconds (decimal string).
    pub valid_duration_seconds: Option<String>,
    /// Transaction valid-start timestamp.
    pub valid_start_timestamp: Option<String>,
}

/// An HBAR transfer within a transaction.
#[derive(Debug, Clone, Deserialize)]
pub struct TransferJson {
    /// Account ID.
    pub account: Option<String>,
    /// Amount in tinybars (negative for debits).
    pub amount: Option<i64>,
    /// Whether this transfer was via an allowance approval.
    pub is_approval: Option<bool>,
}

/// A fungible token transfer within a transaction.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenTransferJson {
    /// Token ID.
    pub token_id: Option<String>,
    /// Account ID.
    pub account: Option<String>,
    /// Transfer amount (negative for debits).
    pub amount: Option<i64>,
    /// Whether this transfer was via an allowance approval.
    pub is_approval: Option<bool>,
}

/// An NFT transfer within a transaction.
#[derive(Debug, Clone, Deserialize)]
pub struct NftTransferJson {
    /// Whether this transfer was via an allowance approval.
    pub is_approval: Option<bool>,
    /// Receiving account.
    pub receiver_account_id: Option<String>,
    /// Sending account.
    pub sender_account_id: Option<String>,
    /// NFT serial number.
    pub serial_number: Option<i64>,
    /// Token ID.
    pub token_id: Option<String>,
}

/// A staking reward transfer within a transaction.
#[derive(Debug, Clone, Deserialize)]
pub struct StakingRewardTransfer {
    /// Rewarded account.
    pub account: Option<String>,
    /// Reward amount in tinybars.
    pub amount: Option<i64>,
}
