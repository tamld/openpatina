//! agent-recall: fast local memory for AI agents. No model and no network is needed to search.

pub mod answer;
pub mod clock;
pub mod decision;
pub mod engine;
pub mod facts;
pub mod folder;
pub mod home;
pub mod import;
pub mod index;
pub mod mcp;
pub mod read_only;
pub mod record;
pub mod store;
pub mod tail;
pub mod trace;
pub mod uses;
pub mod words;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
