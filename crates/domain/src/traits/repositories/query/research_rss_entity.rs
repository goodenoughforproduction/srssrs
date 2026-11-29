use async_trait::async_trait;
use thiserror::Error;

use crate::entities::rss_entity::RssEntity;
use crate::value_objects::rss_entity_filter_strategy::RssEntityFilterStrategy;

#[derive(Debug, Error)]
pub enum ResearchRssEntityError {
    #[error("could not retrieve with strategy: {0} {1}")]
    CouldNotRetrieveWithStrategy(RssEntityFilterStrategy, String),
}

#[async_trait]
pub trait ResearchRssEntity: Send + Sync {
    async fn research_rss_entity(
        &self,
        filter_strategy: RssEntityFilterStrategy,
    ) -> Result<Vec<RssEntity>, ResearchRssEntityError>;
}
