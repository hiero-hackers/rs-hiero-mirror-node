//! Account queries.
//!
//! Reference: <https://docs.hedera.com/hedera/sdks-and-apis/rest-api/accounts>

use crate::client::MirrorNodeClient;
use crate::error::Result;
use crate::models::account::AccountInfo;

/// Queries account data from the mirror node.
///
/// Obtained via [`MirrorNodeClient::accounts`].
pub struct AccountRepository<'a> {
    client: &'a MirrorNodeClient,
}

impl<'a> AccountRepository<'a> {
    pub(crate) fn new(client: &'a MirrorNodeClient) -> Self {
        Self { client }
    }

    /// Look up a single account by its `shard.realm.num` ID.
    ///
    /// Returns `None` if the account does not exist.
    pub async fn find_by_id(&self, account_id: &str) -> Result<Option<AccountInfo>> {
        self.client
            .get_optional(&format!("/api/v1/accounts/{}", account_id))
            .await
    }
}
