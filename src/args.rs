//! Arguments that describe a record or limit a search.

use agent_recall::record::{Record, Scope};
use clap::Args;

#[derive(Args)]
pub struct ScopeArgs {
    /// decision, knowledge, or another kind
    #[arg(long, default_value = "", hide_default_value = true)]
    kind: String,
    /// Only records of this project (exact name)
    #[arg(long, default_value = "", hide_default_value = true)]
    project: String,
    /// Only records about this machine (exact name)
    #[arg(long, default_value = "", hide_default_value = true)]
    host: String,
    /// Only records about this kind of task (exact name)
    #[arg(long, default_value = "", hide_default_value = true)]
    task: String,
    /// For example active or superseded
    #[arg(long, default_value = "", hide_default_value = true)]
    status: String,
}

impl From<ScopeArgs> for Scope {
    fn from(a: ScopeArgs) -> Self {
        Self { kind: a.kind, project: a.project, host: a.host, task: a.task, status: a.status }
    }
}

#[derive(Args)]
pub struct FactArgs {
    /// Details, as long as needed
    #[arg(long, default_value = "", hide_default_value = true)]
    body: String,
    /// Default: made from the kind, the date and the title
    #[arg(long, default_value = "", hide_default_value = true)]
    id: String,
    /// Any word that groups records; decisions need `recall decide`
    #[arg(long, default_value = "knowledge")]
    kind: String,
    /// Project the fact belongs to
    #[arg(long, default_value = "", hide_default_value = true)]
    project: String,
    /// Machine the fact is about
    #[arg(long, default_value = "", hide_default_value = true)]
    host: String,
    /// Kind of task the fact is about
    #[arg(long, default_value = "", hide_default_value = true)]
    task: String,
    /// File, URL or command that shows it
    #[arg(long, default_value = "", hide_default_value = true)]
    source: String,
    /// Extra search words, separated by commas
    #[arg(long, value_delimiter = ',')]
    tags: Vec<String>,
}

impl FactArgs {
    pub fn record(self, title: String) -> Record {
        let Self { body, id, kind, project, host, task, source, tags } = self;
        Record { id, kind, title, body, project, host, task, source, tags, ..Record::default() }
    }
}
