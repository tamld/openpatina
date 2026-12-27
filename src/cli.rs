//! Command line. The help texts are written for an agent that has never seen this tool.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use agent_recall::record::{Record, Scope};

/// Shared local memory for AI agents: decisions with their conditions, and knowledge.
/// Searches need no model and no network.
#[derive(Parser)]
#[command(name = "recall", version, after_help = "New here? Run `recall guide`: it says when to use which command.")]
pub struct Cli {
    /// Data folder [default: $RECALL_HOME, or agent-recall in the user's data folder]
    #[arg(long, global = true, value_name = "DIR")]
    pub home: Option<PathBuf>,
    /// Print JSON instead of text
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Search. Do this before you choose a design, tool, model or setting
    #[command(
        after_help = "Examples:\n  recall ask job queue sqlite\n  recall ask timeout --project web --kind decision -n 10"
    )]
    Ask {
        /// 2 to 6 keywords; search matches words, not meaning
        #[arg(required = true)]
        words: Vec<String>,
        #[command(flatten)]
        scope: ScopeArgs,
        /// Number of records
        #[arg(short = 'n', long, default_value_t = 5)]
        limit: usize,
    },
    /// Print one record in full
    Get { id: String },
    /// Follow links: what a record rests on, or with --back what rests on it
    Trace {
        id: String,
        #[arg(long)]
        back: bool,
        #[arg(long, default_value_t = 5)]
        depth: i64,
    },
    /// Store a choice between options, with its conditions and trade-off (JSON)
    #[command(
        after_help = "Examples:\n  recall decide --example > d.json     then edit d.json\n  recall decide d.json\n  recall decide d.json --to docs/decisions     also write a Markdown file"
    )]
    Decide {
        /// JSON file, or - for standard input
        #[arg(default_value = "-")]
        file: String,
        /// Also write the decision as a Markdown file into this folder
        #[arg(long, value_name = "DIR")]
        to: Option<PathBuf>,
        /// Print a filled-in example and stop
        #[arg(long)]
        example: bool,
    },
    /// Say what a recalled decision did to your work
    #[command(
        after_help = "Example:\n  recall used D-20261227-use-sqlite not_applicable \"Two machines, so its first condition fails\""
    )]
    Used {
        id: String,
        #[arg(value_parser = agent_recall::decision::EFFECTS)]
        effect: String,
        note: String,
        /// Who reports it
        #[arg(long, default_value = "cli")]
        actor: String,
    },
    /// Store a fact, or many records with --jsonl
    #[command(
        after_help = "Examples:\n  recall add \"Port 20128 is 9router\" --body \"LAN only\" --project homelab --tags port,9router\n  cat records.jsonl | recall add --jsonl"
    )]
    Add {
        #[arg(required_unless_present = "jsonl")]
        title: Option<String>,
        #[command(flatten)]
        fact: FactArgs,
        /// Read records from standard input, one JSON object per line
        #[arg(long, conflicts_with = "title")]
        jsonl: bool,
    },
    /// Delete one record
    Rm { id: String },
    /// Mirror a folder of Markdown notes; run it again to pick up changes
    Import {
        folder: PathBuf,
        /// Project name for the notes [default: the folder name]
        #[arg(long)]
        project: Option<String>,
    },
    /// Size of the store; also brings the index up to date
    Status,
    /// Build the search index again from the store
    Reindex,
    /// When to use which command, for agents
    Guide,
    /// Print the skill file, or install it into a skills folder
    Skill {
        /// For example ~/.claude/skills or ~/.codex/skills
        #[arg(long, value_name = "DIR")]
        install: Option<PathBuf>,
    },
    /// Run as an MCP server on standard input and output
    Mcp {
        /// Print the configuration for a client and stop; nothing is changed
        #[arg(long, value_enum)]
        config: Option<Client>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Client {
    Claude,
    Codex,
    Opencode,
}

#[derive(Args)]
pub struct ScopeArgs {
    /// decision, knowledge, or another kind
    #[arg(long, default_value = "", hide_default_value = true)]
    kind: String,
    #[arg(long, default_value = "", hide_default_value = true)]
    project: String,
    #[arg(long, default_value = "", hide_default_value = true)]
    host: String,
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
    #[arg(long, default_value = "", hide_default_value = true)]
    body: String,
    /// Default: made from the kind, the date and the title
    #[arg(long, default_value = "", hide_default_value = true)]
    id: String,
    #[arg(long, default_value = "knowledge")]
    kind: String,
    #[arg(long, default_value = "", hide_default_value = true)]
    project: String,
    #[arg(long, default_value = "", hide_default_value = true)]
    host: String,
    #[arg(long, default_value = "", hide_default_value = true)]
    task: String,
    /// File, URL or command that shows it
    #[arg(long, default_value = "", hide_default_value = true)]
    source: String,
    #[arg(long, value_delimiter = ',')]
    tags: Vec<String>,
}

impl FactArgs {
    pub fn record(self, title: String) -> Record {
        let Self { body, id, kind, project, host, task, source, tags } = self;
        Record { id, kind, title, body, project, host, task, source, tags, ..Record::default() }
    }
}
