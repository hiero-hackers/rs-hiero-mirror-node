//! Network-level queries.
//!
//! Reference: <https://docs.hedera.com/hedera/sdks-and-apis/rest-api/network>

use crate::client::MirrorNodeClient;
use crate::error::Result;
use crate::models::network::{ExchangeRates, NetworkFee, NetworkFeesResponse, NetworkStake, NetworkSupply};

/// Queries network-level data from the mirror node.
///
/// Obtained via [`MirrorNodeClient::network`].
pub struct NetworkRepository<'a> {
    client: &'a MirrorNodeClient,
}

impl<'a> NetworkRepository<'a> {
    pub(crate) fn new(client: &'a MirrorNodeClient) -> Self {
        Self { client }
    }

    /// Get the current and next HBAR-to-USD exchange rates.
    pub async fn exchange_rates(&self) -> Result<Option<ExchangeRates>> {
        self.client
            .get_optional("/api/v1/network/exchangerate")
            .await
    }

    /// Get the estimated gas fees for each transaction type.
    pub async fn fees(&self) -> Result<Vec<NetworkFee>> {
        let resp: NetworkFeesResponse = self.client.get("/api/v1/network/fees").await?;
        Ok(resp.fees.unwrap_or_default())
    }

    /// Get network-wide staking information.
    pub async fn stake(&self) -> Result<Option<NetworkStake>> {
        self.client.get_optional("/api/v1/network/stake").await
    }

    /// Get the network's total and released HBAR supply.
    pub async fn supply(&self) -> Result<Option<NetworkSupply>> {
        self.client.get_optional("/api/v1/network/supply").await
    }
}
