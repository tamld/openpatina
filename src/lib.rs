//! agent-recall: fast local memory for AI agents. No model and no network is needed to search.

pub mod answer;
pub mod engine;
pub mod home;
pub mod import;
pub mod index;
pub mod record;
pub mod stopwords;
pub mod store;
pub mod tail;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
