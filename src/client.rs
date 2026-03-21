//! HTTP client for the Hiero Mirror Node REST API.

use serde::de::DeserializeOwned;

use crate::api;
use crate::error::{MirrorNodeError, Result};
use crate::models::common::Links;
use crate::page::Page;

/// Client for the Hiero Mirror Node REST API.
///
/// Construct with [`MirrorNodeClient::new`], then access domain-specific
/// repositories via [`accounts`](Self::accounts), [`tokens`](Self::tokens),
/// etc.
#[derive(Clone, Debug)]
pub struct MirrorNodeClient {
    pub(crate) http: reqwest::Client,
    pub(crate) base_url: String,
}

impl MirrorNodeClient {
    /// Create a new client for the given mirror node base URL.
    ///
    /// The URL should include the scheme and host, e.g.
    /// `"https://mainnet.mirrornode.hedera.com"`.
    pub fn new(base_url: impl Into<String>) -> Self {
        let mut url = base_url.into();
        while url.ends_with('/') {
            url.pop();
        }
        Self {
            http: reqwest::Client::new(),
            base_url: url,
        }
    }

    /// GET a single entity. Returns `Err(NotFound)` on HTTP 404.
    pub(crate) async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.http.get(&url).send().await?;
        let status = resp.status();

        if status == reqwest::StatusCode::NOT_FOUND {
            return Err(MirrorNodeError::NotFound);
        }
        if !status.is_success() {
            let message = resp.text().await.unwrap_or_default();
            return Err(MirrorNodeError::Api {
                status: status.as_u16(),
                message,
            });
        }

        let body = resp.text().await?;
        Ok(serde_json::from_str(&body)?)
    }

    /// GET a single entity, returning `None` on 404.
    pub(crate) async fn get_optional<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<Option<T>> {
        match self.get(path).await {
            Ok(v) => Ok(Some(v)),
            Err(MirrorNodeError::NotFound) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// GET a paginated list endpoint.
    ///
    /// `wrapper_key` is the JSON key wrapping the array (e.g. `"tokens"`).
    pub(crate) async fn get_page<T: DeserializeOwned>(
        &self,
        path: &str,
        wrapper_key: &'static str,
    ) -> Result<Page<T>> {
        self.get_page_internal(path, wrapper_key, 0, path.to_string())
            .await
    }

    /// Fetch a specific page by path, used internally by [`Page::next`].
    pub(crate) async fn get_page_internal<T: DeserializeOwned>(
        &self,
        path: &str,
        wrapper_key: &'static str,
        page_index: usize,
        first_path: String,
    ) -> Result<Page<T>> {
        let url = if path.starts_with("http") {
            path.to_string()
        } else {
            format!("{}{}", self.base_url, path)
        };

        let resp = self.http.get(&url).send().await?;
        let status = resp.status();

        if !status.is_success() {
            if status == reqwest::StatusCode::NOT_FOUND {
                return Err(MirrorNodeError::NotFound);
            }
            let message = resp.text().await.unwrap_or_default();
            return Err(MirrorNodeError::Api {
                status: status.as_u16(),
                message,
            });
        }

        let body = resp.text().await?;
        let value: serde_json::Value = serde_json::from_str(&body)?;

        let items_value = value
            .get(wrapper_key)
            .cloned()
            .unwrap_or(serde_json::Value::Array(vec![]));
        let data: Vec<T> = serde_json::from_value(items_value)?;

        let next_link = value
            .get("links")
            .and_then(|l| serde_json::from_value::<Links>(l.clone()).ok())
            .and_then(|l| l.next);

        Ok(Page {
            data,
            next_link,
            client: self.clone(),
            wrapper_key,
            page_index,
            first_path,
        })
    }

    /// Account queries.
    pub fn accounts(&self) -> api::AccountRepository<'_> {
        api::AccountRepository::new(self)
    }

    /// Token queries.
    pub fn tokens(&self) -> api::TokenRepository<'_> {
        api::TokenRepository::new(self)
    }

    /// NFT queries.
    pub fn nfts(&self) -> api::NftRepository<'_> {
        api::NftRepository::new(self)
    }

    /// Transaction queries.
    pub fn transactions(&self) -> api::TransactionRepository<'_> {
        api::TransactionRepository::new(self)
    }

    /// Topic queries.
    pub fn topics(&self) -> api::TopicRepository<'_> {
        api::TopicRepository::new(self)
    }

    /// Contract queries.
    pub fn contracts(&self) -> api::ContractRepository<'_> {
        api::ContractRepository::new(self)
    }

    /// Network-level queries.
    pub fn network(&self) -> api::NetworkRepository<'_> {
        api::NetworkRepository::new(self)
    }
}
