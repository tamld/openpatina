//! Starts other programs for `recall doctor`: the clients, and the memory in the way a client starts it.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use openpatina::Result;
use serde_json::{Value, json};

const LIMIT: Duration = Duration::from_secs(60);

/// The file that a client would start for this name. Windows needs the ending, and npm installs `.cmd` files.
pub fn find(name: &str) -> Option<PathBuf> {
    let endings: &[&str] = if cfg!(windows) { &["", ".exe", ".cmd", ".bat"] } else { &[""] };
    let in_folder = |folder: &Path| endings.iter().map(|e| folder.join(format!("{name}{e}"))).find(|f| can_run(f));
    if name.contains(['/', '\\']) {
        return in_folder(Path::new(""));
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).filter(|f| !of_windows(f)).find_map(|folder| in_folder(&folder))
}

#[cfg(windows)]
fn can_run(file: &Path) -> bool {
    file.is_file() && file.extension().is_some()
}

#[cfg(unix)]
fn can_run(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    file.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Linux inside Windows (WSL) has the programs of Windows on PATH. They have settings of their own, in which a path
/// of Linux would be wrong.
fn of_windows(folder: &Path) -> bool {
    let drive = folder.strip_prefix("/mnt").ok().and_then(|f| f.iter().next()).is_some_and(|d| d.len() == 1);
    cfg!(target_os = "linux") && drive && std::env::var_os("WSL_DISTRO_NAME").is_some()
}

/// The surroundings in which a client starts the memory.
#[derive(Default)]
pub struct Around<'a> {
    /// `RECALL_HOME` from the settings of the client.
    pub memory: Option<&'a str>,
    /// Variables that the client keeps to itself.
    pub hidden: &'a [&'a str],
}

/// Output of a program that ended well, or why it did not. Standard input is closed after `input`.
pub fn run(program: &Path, args: &[&str], input: &str, around: &Around) -> Result<String> {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for name in around.hidden {
        command.env_remove(name);
    }
    if let Some(folder) = around.memory {
        command.env("RECALL_HOME", folder);
    }
    let name = program.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let mut child = command.spawn().map_err(|e| format!("{name} does not start: {e}"))?;
    // A program that ends early closes its input; its exit code says more than this error.
    let _ = child.stdin.take().map(|mut to| to.write_all(input.as_bytes()));
    let (out, err) = (collect(child.stdout.take()), collect(child.stderr.take()));
    let end = Instant::now() + LIMIT;
    let status = loop {
        match child.try_wait()? {
            Some(status) => break status,
            None if Instant::now() > end => {
                child.kill()?;
                child.wait()?;
                return Err(format!("{name} {} did not end within {} s", args.join(" "), LIMIT.as_secs()).into());
            }
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    };
    // A helper that a client leaves running may keep the pipe open.
    let read = |from: mpsc::Receiver<String>| from.recv_timeout(Duration::from_secs(5)).ok();
    if !status.success() {
        let why = read(err).unwrap_or_default();
        let why = why.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("no message").to_owned();
        return Err(format!("{name} {} failed ({status}): {why}", args.join(" ")).into());
    }
    Ok(read(out).ok_or_else(|| format!("{name} {} did not close its output", args.join(" ")))?)
}

fn collect(from: Option<impl Read + Send + 'static>) -> mpsc::Receiver<String> {
    let (to, result) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut from) = from {
            let _ = from.read_to_end(&mut bytes);
        }
        let _ = to.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    result
}

/// Folder and size of the memory that answers.
pub struct Memory {
    pub folder: String,
    pub records: i64,
}

/// Does what a client does: starts the server, says hello, asks a question.
pub fn memory(program: &Path, before: &[&str], around: &Around) -> Result<Memory> {
    let hello = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "doctor", "version": "1"}}});
    let ask = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
        "name": "memory_ask", "arguments": {"words": "openpatina"}}});
    let with = |last: &[&'static str]| [before, last].concat();
    let out = run(program, &with(&["mcp"]), &format!("{hello}\n{ask}\n"), around)?;
    let answers: Vec<Value> = out.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let answer = |id: i64| answers.iter().find(|a| a["id"] == id).map(|a| &a["result"]);
    if answer(1).is_none_or(|r| r["serverInfo"]["name"] != "openpatina") {
        return Err("the server does not say that it is openpatina".into());
    }
    if answer(2).is_none_or(|r| r["isError"] != false) {
        return Err("the server starts, but memory_ask fails".into());
    }
    let status: Value = serde_json::from_str(&run(program, &with(&["status", "--json"]), "", around)?)?;
    Ok(Memory {
        folder: status["folder"].as_str().unwrap_or_default().to_owned(),
        records: status["records"].as_i64().unwrap_or_default(),
    })
}
