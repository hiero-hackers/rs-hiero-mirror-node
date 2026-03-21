//! Cursor-based pagination for mirror node list endpoints.

use serde::de::DeserializeOwned;

use crate::client::MirrorNodeClient;
use crate::error::Result;

/// A page of results from a paginated mirror node endpoint.
///
/// Use [`has_next`](Self::has_next) and [`next`](Self::next) to iterate
/// through pages.
#[derive(Debug, Clone)]
pub struct Page<T> {
    pub(crate) data: Vec<T>,
    pub(crate) next_link: Option<String>,
    pub(crate) client: MirrorNodeClient,
    pub(crate) wrapper_key: &'static str,
    pub(crate) page_index: usize,
    pub(crate) first_path: String,
}

impl<T: DeserializeOwned> Page<T> {
    /// The items on this page.
    pub fn data(&self) -> &[T] {
        &self.data
    }

    /// Consume the page and return its items.
    pub fn into_data(self) -> Vec<T> {
        self.data
    }

    /// Number of items on this page.
    pub fn size(&self) -> usize {
        self.data.len()
    }

    /// Zero-based index of this page.
    pub fn page_index(&self) -> usize {
        self.page_index
    }

    /// Whether a subsequent page exists.
    pub fn has_next(&self) -> bool {
        self.next_link.is_some()
    }

    /// Whether this is the first page.
    pub fn is_first(&self) -> bool {
        self.page_index == 0
    }

    /// Fetch the next page, or `None` if this is the last page.
    pub async fn next(&self) -> Result<Option<Page<T>>> {
        match &self.next_link {
            Some(link) => {
                let page = self
                    .client
                    .get_page_internal(
                        link,
                        self.wrapper_key,
                        self.page_index + 1,
                        self.first_path.clone(),
                    )
                    .await?;
                Ok(Some(page))
            }
            None => Ok(None),
        }
    }

    /// Re-fetch the first page.
    pub async fn first(&self) -> Result<Page<T>> {
        self.client
            .get_page_internal(&self.first_path, self.wrapper_key, 0, self.first_path.clone())
            .await
    }
}
