use async_trait::async_trait;

use crate::entities::rss_entity::RssEntity;
use crate::value_objects::rss_entity_filter_strategy::RssEntityFilterStrategy;

#[async_trait]
pub trait ResearchRssEntity: Send + Sync {
    async fn research_rss_entity(
        &self,
        filter_strategy: RssEntityFilterStrategy,
    ) -> Vec<RssEntity>;
}
