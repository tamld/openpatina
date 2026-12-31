//! Command line. The help texts are written for an agent that has never seen this tool.

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

use crate::args::{FactArgs, ScopeArgs};

/// Shared local memory for AI agents: decisions with their conditions, and knowledge.
/// Searches need no model and no network.
#[derive(Parser)]
#[command(name = "recall", version, after_help = "New here? Run `recall guide`: it says when to use which command.")]
pub struct Cli {
    /// Data folder [default: $RECALL_HOME, or openpatina in the user's data folder]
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
    Get {
        /// Record id, as shown in square brackets by `recall ask`
        id: String,
    },
    /// Follow links: what a record rests on, or with --back what rests on it
    Trace {
        /// Record id to start from
        id: String,
        /// Go the other way: what links to this record, for example what replaced it
        #[arg(long)]
        back: bool,
        /// How many links to follow in a row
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
        /// Also write the decision as a Markdown file into this folder [default: `decisions` in .recall.json]
        #[arg(long, value_name = "DIR")]
        to: Option<PathBuf>,
        /// Print a filled-in example and stop
        #[arg(long)]
        example: bool,
    },
    /// Say what a recalled decision did to your work, or how a choice turned out
    #[command(
        after_help = "Example:\n  recall used D-20261227-use-sqlite not_applicable \"Two machines, so its first condition fails\""
    )]
    Used {
        /// Record id of the decision
        id: String,
        /// followed: you did what it says; changed_plan: you did something else because of it; not_applicable: a condition
        /// failed; worked or failed: how the choice turned out later
        #[arg(value_parser = openpatina::uses::EFFECTS)]
        effect: String,
        /// What you did, or which condition failed, in one sentence
        note: String,
        /// Who reports it
        #[arg(long, default_value = "cli")]
        actor: String,
    },
    /// Store a fact, or many records with --jsonl
    #[command(
        after_help = "Examples:\n  recall add \"Port 8080 is the proxy\" --body \"LAN only\" --project web --tags port,proxy\n  cat records.jsonl | recall add --jsonl"
    )]
    Add {
        /// The fact in one sentence
        #[arg(required_unless_present = "jsonl")]
        title: Option<String>,
        #[command(flatten)]
        fact: FactArgs,
        /// Read records from standard input, one JSON object per line. Fields: title (required),
        /// body, id, kind, status, project, host, task, source, created, tags, links [{rel, to}]
        #[arg(long, conflicts_with = "title")]
        jsonl: bool,
    },
    /// Delete one record
    Rm {
        /// Record id
        id: String,
    },
    /// Write records, links and dated uses to a JSON Lines file. Secrets are not filtered
    Export {
        /// New file to take to another machine with `recall import --jsonl FILE`
        file: PathBuf,
        /// Only this project (exact name). Links to other projects stay
        #[arg(long)]
        project: Option<String>,
        /// Replace an existing file
        #[arg(long)]
        force: bool,
    },
    /// Mirror a Markdown folder or take over a complete export with --jsonl
    Import {
        /// Folder with Markdown files (including subfolders), or an export file with --jsonl
        path: PathBuf,
        /// Read a file from recall export. A conflict stops the whole import
        #[arg(long, conflicts_with = "project")]
        jsonl: bool,
        /// Project name for the notes [default: the folder name]
        #[arg(long)]
        project: Option<String>,
    },
    /// Size of the store; also brings the index up to date
    Status,
    /// Build the search index again from the store
    Reindex,
    /// When to use which command, and what is open in this project; for agents
    Guide,
    /// Check that the agents on this machine can reach the memory and are told to ask it
    #[command(
        after_help = "Without --fix nothing is changed. Examples:\n  recall doctor\n  recall doctor --fix --client codex"
    )]
    Doctor {
        /// Add what is missing: the MCP server through the client's own command, the reminder at the end of its
        /// instruction file for all projects. What is there stays, with a copy of each file next to it
        #[arg(long)]
        fix: bool,
        /// Only this client; can be given more than once [default: all that are installed]
        #[arg(long, value_enum)]
        client: Vec<Client>,
    },
    /// Print the skill file, or install it into a skills folder
    Skill {
        /// For example ~/.claude/skills or ~/.codex/skills
        #[arg(long, value_name = "DIR")]
        install: Option<PathBuf>,
    },
    /// For clients that run a program before each request: adds decisions that fit the request
    #[command(after_help = "Example:\n  recall hook --config claude     prints what to add to the settings")]
    Hook {
        /// Print the configuration for a client and stop; nothing is changed
        #[arg(long, value_enum)]
        config: Option<HookClient>,
    },
    /// Run as an MCP server on standard input and output
    Mcp {
        /// Print the configuration and the reminder line for a client and stop; nothing is changed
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

#[derive(Clone, Copy, ValueEnum)]
pub enum HookClient {
    Claude,
    Codex,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    /// An agent has only the help text, so nothing in it may be left unexplained.
    #[test]
    fn every_command_and_argument_is_described() {
        for c in super::Cli::command().get_subcommands() {
            assert!(c.get_about().is_some(), "{}", c.get_name());
            for a in c.get_arguments() {
                assert!(a.get_help().is_some(), "{} {}", c.get_name(), a.get_id());
            }
        }
    }
}
