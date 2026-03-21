//! Token queries.
//!
//! Reference: <https://docs.hedera.com/hedera/sdks-and-apis/rest-api/tokens>

use crate::client::MirrorNodeClient;
use crate::error::Result;
use crate::models::balance::TokenDistributionBalance;
use crate::models::token::{TokenInfo, TokenRelationship};
use crate::page::Page;

/// Queries token data from the mirror node.
///
/// Obtained via [`MirrorNodeClient::tokens`].
pub struct TokenRepository<'a> {
    client: &'a MirrorNodeClient,
}

impl<'a> TokenRepository<'a> {
    pub(crate) fn new(client: &'a MirrorNodeClient) -> Self {
        Self { client }
    }

    /// List tokens associated with the given account.
    pub async fn find_by_account(&self, account_id: &str) -> Result<Page<TokenRelationship>> {
        self.client
            .get_page(
                &format!("/api/v1/accounts/{}/tokens", account_id),
                "tokens",
            )
            .await
    }

    /// Look up a single token by its ID. Returns `None` if not found.
    pub async fn find_by_id(&self, token_id: &str) -> Result<Option<TokenInfo>> {
        self.client
            .get_optional(&format!("/api/v1/tokens/{}", token_id))
            .await
    }

    /// List all balance holders for a token.
    pub async fn get_balances(&self, token_id: &str) -> Result<Page<TokenDistributionBalance>> {
        self.client
            .get_page(
                &format!("/api/v1/tokens/{}/balances", token_id),
                "balances",
            )
            .await
    }

    /// Get the balance of a specific account for a token.
    pub async fn get_balances_for_account(
        &self,
        token_id: &str,
        account_id: &str,
    ) -> Result<Page<TokenDistributionBalance>> {
        self.client
            .get_page(
                &format!(
                    "/api/v1/tokens/{}/balances?account.id={}",
                    token_id, account_id
                ),
                "balances",
            )
            .await
    }
}
