use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RssEntity {
    pub url: Url,
}
