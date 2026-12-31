//! OpenPatina: decision memory for AI coding agents. No model and no network is needed to search.

pub mod answer;
pub mod brief;
pub mod clock;
pub mod decide;
pub mod decision;
pub mod engine;
pub mod facts;
pub mod fault;
pub mod folder;
pub mod home;
pub mod hook;
pub mod import;
pub mod index;
pub mod lists;
pub mod mcp;
pub mod project;
pub mod read_only;
pub mod record;
pub mod rivals;
pub mod shell;
pub mod store;
pub mod tail;
pub mod trace;
pub mod transfer;
pub mod uses;
pub mod view;
pub mod words;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
