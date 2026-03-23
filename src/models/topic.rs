//! Consensus topic data from the mirror node.

use serde::Deserialize;

use super::common::{Key, TimestampRange};
use super::fees::FixedFee;

/// Topic information returned by `GET /api/v1/topics/{id}`.
#[derive(Debug, Clone, Deserialize)]
pub struct Topic {
    /// Topic ID.
    pub topic_id: Option<String>,
    /// Admin key.
    pub admin_key: Option<Key>,
    /// Submit key.
    pub submit_key: Option<Key>,
    /// Fee schedule key.
    pub fee_schedule_key: Option<Key>,
    /// Auto-renew payer account.
    pub auto_renew_account: Option<String>,
    /// Auto-renew period in seconds.
    pub auto_renew_period: Option<i64>,
    /// When the topic was created.
    pub created_timestamp: Option<String>,
    /// Whether the topic has been deleted.
    pub deleted: Option<bool>,
    /// Topic memo.
    pub memo: Option<String>,
    /// Validity timestamp range.
    pub timestamp: Option<TimestampRange>,
    /// Keys exempt from custom fees.
    pub fee_exempt_key_list: Option<Vec<Key>>,
    /// Custom fees for submitting messages.
    pub custom_fees: Option<ConsensusCustomFees>,
}

/// Custom fees specific to consensus topics.
#[derive(Debug, Clone, Deserialize)]
pub struct ConsensusCustomFees {
    /// When the fee schedule was set.
    pub created_timestamp: Option<String>,
    /// Fixed fees charged per message submission.
    pub fixed_fees: Option<Vec<FixedFee>>,
}

/// Transaction ID within a chunk info object.
#[derive(Debug, Clone, Deserialize)]
pub struct ChunkTransactionId {
    /// Payer account ID.
    pub account_id: Option<String>,
    /// Transaction nonce.
    pub nonce: Option<i32>,
    /// Whether the transaction was scheduled.
    pub scheduled: Option<bool>,
    /// Valid start timestamp.
    pub transaction_valid_start: Option<String>,
}

/// Chunk info for multi-part topic messages.
#[derive(Debug, Clone, Deserialize)]
pub struct ChunkInfo {
    /// Transaction ID of the first chunk.
    pub initial_transaction_id: Option<ChunkTransactionId>,
    /// Chunk number (1-based).
    pub number: Option<i32>,
    /// Total number of chunks.
    pub total: Option<i32>,
}

/// A single message submitted to a topic.
#[derive(Debug, Clone, Deserialize)]
pub struct TopicMessage {
    /// Chunk info for multi-part messages.
    pub chunk_info: Option<ChunkInfo>,
    /// Consensus timestamp.
    pub consensus_timestamp: Option<String>,
    /// Base64-encoded message content.
    pub message: Option<String>,
    /// Account that paid for the message.
    pub payer_account_id: Option<String>,
    /// Base64-encoded running hash.
    pub running_hash: Option<String>,
    /// Running hash algorithm version.
    pub running_hash_version: Option<i32>,
    /// Message sequence number within the topic.
    pub sequence_number: Option<i64>,
    /// Topic ID.
    pub topic_id: Option<String>,
}
