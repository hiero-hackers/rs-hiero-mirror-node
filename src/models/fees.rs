//! Custom fee types attached to tokens.

use serde::Deserialize;

/// A fixed fee charged per token operation.
#[derive(Debug, Clone, Deserialize)]
pub struct FixedFee {
    /// Whether all fee collectors are exempt.
    pub all_collectors_are_exempt: Option<bool>,
    /// Fee amount in the smallest denomination.
    pub amount: Option<i64>,
    /// Account collecting the fee.
    pub collector_account_id: Option<String>,
    /// Token used to denominate the fee.
    pub denominating_token_id: Option<String>,
}

/// Numerator/denominator pair for fractional and royalty fees.
#[derive(Debug, Clone, Deserialize)]
pub struct FractionalFeeAmount {
    /// Numerator.
    pub numerator: Option<i64>,
    /// Denominator.
    pub denominator: Option<i64>,
}

/// A fractional fee charged as a ratio of the transfer amount.
#[derive(Debug, Clone, Deserialize)]
pub struct FractionalFee {
    /// Whether all fee collectors are exempt.
    pub all_collectors_are_exempt: Option<bool>,
    /// Fraction of the transfer to charge.
    pub amount: Option<FractionalFeeAmount>,
    /// Account collecting the fee.
    pub collector_account_id: Option<String>,
    /// Token used to denominate the fee.
    pub denominating_token_id: Option<String>,
    /// Maximum fee amount.
    pub maximum: Option<i64>,
    /// Minimum fee amount.
    pub minimum: Option<i64>,
    /// Whether the fee is deducted from the transferred amount.
    pub net_of_transfers: Option<bool>,
}

/// Fallback fee for royalty fees when no fungible value is exchanged.
#[derive(Debug, Clone, Deserialize)]
pub struct RoyaltyFallbackFee {
    /// Fallback amount.
    pub amount: Option<i64>,
    /// Token used to denominate the fallback.
    pub denominating_token_id: Option<String>,
}

/// A royalty fee charged on NFT transfers.
#[derive(Debug, Clone, Deserialize)]
pub struct RoyaltyFee {
    /// Whether all fee collectors are exempt.
    pub all_collectors_are_exempt: Option<bool>,
    /// Royalty fraction.
    pub amount: Option<FractionalFeeAmount>,
    /// Account collecting the fee.
    pub collector_account_id: Option<String>,
    /// Fallback fee when no fungible value is exchanged.
    pub fallback_fee: Option<RoyaltyFallbackFee>,
}

/// Aggregated custom fees for a token.
#[derive(Debug, Clone, Deserialize)]
pub struct CustomFees {
    /// When the fee schedule was created.
    pub created_timestamp: Option<String>,
    /// Fixed fees.
    pub fixed_fees: Option<Vec<FixedFee>>,
    /// Fractional fees.
    pub fractional_fees: Option<Vec<FractionalFee>>,
    /// Royalty fees.
    pub royalty_fees: Option<Vec<RoyaltyFee>>,
}
