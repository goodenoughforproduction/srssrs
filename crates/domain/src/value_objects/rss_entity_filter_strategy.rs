use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RssEntityFilterStrategy {
    All,
}

impl fmt::Display for RssEntityFilterStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => write!(f, "All"),
        }
    }
}
