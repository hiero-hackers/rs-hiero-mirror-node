//! Contract queries.
//!
//! Reference: <https://docs.hedera.com/hedera/sdks-and-apis/rest-api/accounts>

use crate::client::MirrorNodeClient;
use crate::error::Result;
use crate::models::contract::Contract;
use crate::page::Page;

/// Queries smart contract data from the mirror node.
///
/// Obtained via [`MirrorNodeClient::contracts`].
pub struct ContractRepository<'a> {
    client: &'a MirrorNodeClient,
}

impl<'a> ContractRepository<'a> {
    pub(crate) fn new(client: &'a MirrorNodeClient) -> Self {
        Self { client }
    }

    /// List all contracts on the network.
    pub async fn find_all(&self) -> Result<Page<Contract>> {
        self.client
            .get_page("/api/v1/contracts", "contracts")
            .await
    }

    /// Look up a contract by its ID. Returns `None` if not found.
    pub async fn find_by_id(&self, contract_id: &str) -> Result<Option<Contract>> {
        self.client
            .get_optional(&format!("/api/v1/contracts/{}", contract_id))
            .await
    }
}
