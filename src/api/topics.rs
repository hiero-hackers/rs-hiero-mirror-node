//! Topic queries.
//!
//! Reference: <https://docs.hedera.com/hedera/sdks-and-apis/rest-api/topics>

use crate::client::MirrorNodeClient;
use crate::error::Result;
use crate::models::topic::{Topic, TopicMessage};
use crate::page::Page;

/// Queries consensus topic data from the mirror node.
///
/// Obtained via [`MirrorNodeClient::topics`].
pub struct TopicRepository<'a> {
    client: &'a MirrorNodeClient,
}

impl<'a> TopicRepository<'a> {
    pub(crate) fn new(client: &'a MirrorNodeClient) -> Self {
        Self { client }
    }

    /// Look up a topic by its ID. Returns `None` if not found.
    pub async fn find_by_id(&self, topic_id: &str) -> Result<Option<Topic>> {
        self.client
            .get_optional(&format!("/api/v1/topics/{}", topic_id))
            .await
    }

    /// List messages submitted to a topic.
    pub async fn get_messages(&self, topic_id: &str) -> Result<Page<TopicMessage>> {
        self.client
            .get_page(
                &format!("/api/v1/topics/{}/messages", topic_id),
                "messages",
            )
            .await
    }

    /// Get a specific topic message by its sequence number. Returns `None` if not found.
    pub async fn get_message_by_sequence_number(
        &self,
        topic_id: &str,
        sequence_number: i64,
    ) -> Result<Option<TopicMessage>> {
        self.client
            .get_optional(&format!(
                "/api/v1/topics/{}/messages/{}",
                topic_id, sequence_number
            ))
            .await
    }
}
