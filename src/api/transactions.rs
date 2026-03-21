//! Transaction queries.
//!
//! Reference: <https://docs.hedera.com/hedera/sdks-and-apis/rest-api/transactions>

use crate::client::MirrorNodeClient;
use crate::error::{MirrorNodeError, Result};
use crate::models::transaction::TransactionInfo;
use crate::page::Page;

/// Queries transaction history from the mirror node.
///
/// Obtained via [`MirrorNodeClient::transactions`].
pub struct TransactionRepository<'a> {
    client: &'a MirrorNodeClient,
}

impl<'a> TransactionRepository<'a> {
    pub(crate) fn new(client: &'a MirrorNodeClient) -> Self {
        Self { client }
    }

    /// List transactions for the given account.
    pub async fn find_by_account(&self, account_id: &str) -> Result<Page<TransactionInfo>> {
        self.client
            .get_page(
                &format!("/api/v1/transactions?account.id={}", account_id),
                "transactions",
            )
            .await
    }

    /// List transactions for an account filtered by transaction type.
    ///
    /// The `transaction_type` is the protocol name (e.g. `"CRYPTOTRANSFER"`).
    pub async fn find_by_account_and_type(
        &self,
        account_id: &str,
        transaction_type: &str,
    ) -> Result<Page<TransactionInfo>> {
        self.client
            .get_page(
                &format!(
                    "/api/v1/transactions?account.id={}&transactiontype={}",
                    account_id, transaction_type
                ),
                "transactions",
            )
            .await
    }

    /// List transactions for an account filtered by result (`"success"` or `"fail"`).
    pub async fn find_by_account_and_result(
        &self,
        account_id: &str,
        result: &str,
    ) -> Result<Page<TransactionInfo>> {
        self.client
            .get_page(
                &format!(
                    "/api/v1/transactions?account.id={}&result={}",
                    account_id, result
                ),
                "transactions",
            )
            .await
    }

    /// List transactions for an account filtered by balance modification direction
    /// (`"credit"` or `"debit"`).
    pub async fn find_by_account_and_modification(
        &self,
        account_id: &str,
        modification: &str,
    ) -> Result<Page<TransactionInfo>> {
        self.client
            .get_page(
                &format!(
                    "/api/v1/transactions?account.id={}&type={}",
                    account_id, modification
                ),
                "transactions",
            )
            .await
    }

    /// Look up a transaction by its ID string. Returns the first match, or `None`.
    pub async fn find_by_id(&self, transaction_id: &str) -> Result<Option<TransactionInfo>> {
        let page: std::result::Result<Page<TransactionInfo>, _> = self
            .client
            .get_page(
                &format!("/api/v1/transactions/{}", transaction_id),
                "transactions",
            )
            .await;

        match page {
            Ok(p) => Ok(p.into_data().into_iter().next()),
            Err(MirrorNodeError::NotFound) => Ok(None),
            Err(e) => Err(e),
        }
    }
}
