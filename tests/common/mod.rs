//! Helpers for the tests. Each test file uses only a part of them.
#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use agent_recall::decision::{Decision, Rejected};
use agent_recall::engine::Engine;

/// A folder that is removed again when the test ends.
pub struct Temp(pub PathBuf);
impl Temp {
    pub fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let name = format!("recall-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
        let dir = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    pub fn engine(&self) -> Engine {
        Engine::open(&self.0.join("data")).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A data folder for the real program, removed again when the test ends.
pub struct Home(pub PathBuf);
impl Home {
    pub fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("recall-program-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs outside of any project, so that nothing is written into this repository.
pub fn run(home: &Path, args: &[&str], input: &str) -> Output {
    run_in(&std::env::temp_dir(), home, args, input)
}

pub fn run_in(cwd: &Path, home: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_recall"))
        .env("RECALL_HOME", home)
        .current_dir(cwd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

pub fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

pub fn decision(title: &str) -> Decision {
    Decision {
        title: title.into(),
        choice: "SQLite".into(),
        reason: "One machine".into(),
        trade_off: "No second machine".into(),
        applies_when: vec!["One machine".into()],
        rejected: vec![Rejected { option: "Redis".into(), why_not: "One more service".into() }],
        evidence: vec!["file:load-test.md".into()],
        decided_by: "agent".into(),
        ..Decision::default()
    }
}
