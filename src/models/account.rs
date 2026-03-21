//! Account information from the mirror node.

use serde::Deserialize;

/// Nested balance object inside the account response.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct AccountBalanceJson {
    pub balance: Option<i64>,
}

/// Account information returned by `GET /api/v1/accounts/{id}`.
#[derive(Debug, Clone, Deserialize)]
pub struct AccountInfo {
    /// Account ID in `shard.realm.num` format.
    #[serde(rename = "account")]
    pub account_id: Option<String>,
    /// EVM-compatible address.
    pub evm_address: Option<String>,
    /// Raw balance object from the REST response.
    #[serde(rename = "balance")]
    pub(crate) balance_obj: Option<AccountBalanceJson>,
    /// Ethereum transaction nonce.
    pub ethereum_nonce: Option<i64>,
    /// Unclaimed staking reward in tinybars.
    pub pending_reward: Option<i64>,
}

impl AccountInfo {
    /// Account balance in tinybars.
    pub fn balance(&self) -> i64 {
        self.balance_obj
            .as_ref()
            .and_then(|b| b.balance)
            .unwrap_or(0)
    }
}
