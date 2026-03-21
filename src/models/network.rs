//! Network-level data from the mirror node.

use serde::Deserialize;

use super::common::TimestampRange;

/// A single exchange rate snapshot.
#[derive(Debug, Clone, Deserialize)]
pub struct ExchangeRate {
    /// USD cent equivalent.
    pub cent_equivalent: Option<i32>,
    /// HBAR equivalent.
    pub hbar_equivalent: Option<i32>,
    /// Expiration time as epoch seconds.
    pub expiration_time: Option<i64>,
}

/// Current and next exchange rates.
#[derive(Debug, Clone, Deserialize)]
pub struct ExchangeRates {
    /// Currently active rate.
    pub current_rate: Option<ExchangeRate>,
    /// Upcoming rate.
    pub next_rate: Option<ExchangeRate>,
    /// Response timestamp.
    pub timestamp: Option<String>,
}

/// Fee for a specific transaction type.
#[derive(Debug, Clone, Deserialize)]
pub struct NetworkFee {
    /// Gas cost in tinybars.
    pub gas: Option<i64>,
    /// Transaction type name.
    pub transaction_type: Option<String>,
}

/// Internal wrapper for `GET /api/v1/network/fees`.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct NetworkFeesResponse {
    pub fees: Option<Vec<NetworkFee>>,
}

/// Network-wide staking information.
#[derive(Debug, Clone, Deserialize)]
pub struct NetworkStake {
    /// Maximum tinybar that can be staked for reward.
    pub max_stake_rewarded: Option<i64>,
    /// Maximum reward rate per whole HBAR.
    pub max_staking_reward_rate_per_hbar: Option<i64>,
    /// Total tinybars to be paid as staking rewards.
    pub max_total_reward: Option<i64>,
    /// Fraction of fees paid to node reward account.
    pub node_reward_fee_fraction: Option<f64>,
    /// Reserved staking rewards in tinybars.
    pub reserved_staking_rewards: Option<i64>,
    /// Balance threshold for staking rewards.
    pub reward_balance_threshold: Option<i64>,
    /// Total stake across all nodes.
    pub stake_total: Option<i64>,
    /// Current staking period.
    pub staking_period: Option<TimestampRange>,
    /// Staking period duration in minutes.
    pub staking_period_duration: Option<i64>,
    /// Number of staking periods stored.
    pub staking_periods_stored: Option<i64>,
    /// Fraction of fees paid as staking rewards.
    pub staking_reward_fee_fraction: Option<f64>,
    /// Staking reward rate in tinybars.
    pub staking_reward_rate: Option<i64>,
    /// Threshold for staking to begin.
    pub staking_start_threshold: Option<i64>,
    /// Unreserved staking reward balance.
    pub unreserved_staking_reward_balance: Option<i64>,
}

/// Network supply information.
#[derive(Debug, Clone, Deserialize)]
pub struct NetworkSupply {
    /// Released supply in tinybars (decimal string).
    pub released_supply: Option<String>,
    /// Total supply in tinybars (decimal string).
    pub total_supply: Option<String>,
    /// Response timestamp.
    pub timestamp: Option<String>,
}
