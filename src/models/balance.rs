//! Token balance distribution from the mirror node.

use serde::Deserialize;

/// A single balance entry from `GET /api/v1/tokens/{id}/balances`.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenDistributionBalance {
    /// Holder account ID.
    pub account: Option<String>,
    /// Token balance.
    pub balance: Option<i64>,
    /// Token decimal places.
    pub decimals: Option<i64>,
}
