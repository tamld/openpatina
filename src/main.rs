use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use agent_recall::engine::Engine;
use agent_recall::record::{Record, Scope};
use agent_recall::{Result, answer, home, import};
use clap::{Args, Parser, Subcommand};

/// Fast local memory for AI agents. Searches need no model and no network.
#[derive(Parser)]
#[command(name = "recall", version)]
struct Cli {
    /// Data folder [default: $RECALL_HOME, or the user's data folder]
    #[arg(long, global = true)]
    home: Option<PathBuf>,
    /// Print JSON for scripts and agents
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Search. Decisions and knowledge come back as separate groups
    Ask {
        words: Vec<String>,
        #[command(flatten)]
        scope: ScopeArgs,
        #[arg(short = 'n', long, default_value_t = 5)]
        limit: usize,
    },
    /// Print one record in full
    Get { id: String },
    /// Follow links from a record: what it rests on, or with --back what rests on it
    Trace {
        id: String,
        #[arg(long)]
        back: bool,
        #[arg(long, default_value_t = 5)]
        depth: i64,
    },
    /// Store records from standard input, one JSON object per line
    Add,
    /// Delete one record
    Rm { id: String },
    /// Mirror a folder of Markdown notes
    Import {
        folder: PathBuf,
        /// Name of the project [default: the folder name]
        #[arg(long)]
        project: Option<String>,
    },
    /// Bring the index up to date and print the size of the store
    Status,
}

#[derive(Args)]
struct ScopeArgs {
    #[arg(long, default_value = "")]
    kind: String,
    #[arg(long, default_value = "")]
    project: String,
    #[arg(long, default_value = "")]
    host: String,
    #[arg(long, default_value = "")]
    task: String,
    #[arg(long, default_value = "")]
    status: String,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("recall: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let mut e = Engine::open(&cli.home.map_or_else(home::default_dir, Ok)?)?;
    match cli.command {
        Command::Ask { words, scope: s, limit } => {
            let scope = Scope { kind: s.kind, project: s.project, host: s.host, task: s.task, status: s.status };
            let found = e.ask(&words.join(" "), &scope, limit)?;
            if cli.json { println!("{}", answer::json(&found)?) } else { print!("{}", answer::text(&found)) }
        }
        Command::Get { id } => {
            let r = e.store.by_id(&id)?.ok_or_else(|| format!("no record: {id}"))?;
            println!("{}", serde_json::to_string_pretty(&r)?);
        }
        Command::Trace { id, back, depth } => {
            for s in e.store.trace(&id, back, depth)? {
                println!("{}{} -{}-> {}", "  ".repeat(s.depth as usize - 1), s.from, s.rel, s.to);
            }
        }
        Command::Add => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text)?;
            let mut records = Vec::new();
            for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
                let r: Record = serde_json::from_str(line).map_err(|e| format!("line {}: {e}", n + 1))?;
                if r.id.is_empty() || r.kind.is_empty() || r.title.is_empty() {
                    return Err(format!("line {}: id, kind and title are required", n + 1).into());
                }
                records.push(r);
            }
            e.put(&records)?;
            println!("stored {}", records.len());
        }
        Command::Rm { id } => {
            if !e.store.delete(&id)? {
                return Err(format!("no record: {id}").into());
            }
            println!("deleted {id}");
        }
        Command::Import { folder, project } => {
            let folder = folder.canonicalize()?;
            let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let r = import::import(&mut e, &folder, &project.unwrap_or(name))?;
            println!("changed {}  unchanged {}  removed {}", r.changed, r.unchanged, r.removed);
            for f in &r.bad_header {
                eprintln!("header is not valid YAML, imported as plain text: {f}");
            }
        }
        Command::Status => {
            let behind = e.refresh(Duration::from_secs(60))?;
            println!("records {}  not indexed {behind}", e.store.count()?);
        }
    }
    Ok(())
}
