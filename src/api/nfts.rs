//! NFT queries.
//!
//! Reference: <https://docs.hedera.com/hedera/core-concepts/tokens/hedera-token-service-hts-native-tokenization/token-types-and-id-formats#non-fungible-tokens>

use crate::client::MirrorNodeClient;
use crate::error::Result;
use crate::models::nft::Nft;
use crate::page::Page;

/// Queries NFT data from the mirror node.
///
/// Obtained via [`MirrorNodeClient::nfts`].
pub struct NftRepository<'a> {
    client: &'a MirrorNodeClient,
}

impl<'a> NftRepository<'a> {
    pub(crate) fn new(client: &'a MirrorNodeClient) -> Self {
        Self { client }
    }

    /// List all NFTs owned by the given account.
    pub async fn find_by_owner(&self, owner_id: &str) -> Result<Page<Nft>> {
        self.client
            .get_page(&format!("/api/v1/accounts/{}/nfts", owner_id), "nfts")
            .await
    }

    /// List all NFT serials for a given token type.
    pub async fn find_by_type(&self, token_id: &str) -> Result<Page<Nft>> {
        self.client
            .get_page(&format!("/api/v1/tokens/{}/nfts", token_id), "nfts")
            .await
    }

    /// Look up a single NFT by token ID and serial number. Returns `None` if not found.
    pub async fn find_by_type_and_serial(
        &self,
        token_id: &str,
        serial_number: i64,
    ) -> Result<Option<Nft>> {
        self.client
            .get_optional(&format!(
                "/api/v1/tokens/{}/nfts/{}",
                token_id, serial_number
            ))
            .await
    }

    /// List NFTs of a specific token type owned by the given account.
    pub async fn find_by_owner_and_type(
        &self,
        owner_id: &str,
        token_id: &str,
    ) -> Result<Page<Nft>> {
        self.client
            .get_page(
                &format!(
                    "/api/v1/tokens/{}/nfts?account.id={}",
                    token_id, owner_id
                ),
                "nfts",
            )
            .await
    }
}
