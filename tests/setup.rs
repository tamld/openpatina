//! What the program prints for other programs, and where it can be used.
#![cfg(unix)]

mod common;

use std::process::Command;

use common::{Temp, text};
use openpatina::record::Record;

#[test]
fn printed_commands_are_safe_in_a_folder_with_an_odd_name() {
    let t = Temp::new();
    let folder = t.0.join("it's $(touch PWNED) `x`");
    std::fs::create_dir_all(&folder).unwrap();
    let program = folder.join("recall");
    std::fs::copy(env!("CARGO_BIN_EXE_recall"), &program).unwrap();
    let config = Command::new(&program).args(["hook", "--config", "claude"]).output().unwrap().stdout;
    let config = String::from_utf8(config).unwrap();
    let json: serde_json::Value = serde_json::from_str(config.split_once('\n').unwrap().1).unwrap();
    let hook =
        json["hooks"]["UserPromptSubmit"][0]["hooks"][0]["command"].as_str().unwrap().replace(" hook", " --version");
    let add = Command::new(&program).args(["mcp", "--config", "claude"]).output().unwrap().stdout;
    let add = String::from_utf8(add).unwrap().lines().next().unwrap().replace(" mcp", " --version");
    for line in [hook, add.split(" -- ").nth(1).unwrap().into()] {
        let out = Command::new("sh").args(["-c", &line]).current_dir(&t.0).output().unwrap();
        assert!(String::from_utf8_lossy(&out.stdout).starts_with("recall "), "{line}");
    }
    assert!(!t.0.join("PWNED").exists());
}

#[test]
fn a_read_only_memory_is_found_by_a_relative_path() {
    use std::os::unix::fs::PermissionsExt;
    let t = Temp::new();
    t.engine().put(&[Record { id: "a".into(), title: "proxy".into(), ..Record::default() }]).unwrap();
    let file = t.0.join("data/records.sqlite");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o400)).unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_recall")).args(["--home", "data", "ask", "proxy"]).current_dir(&t.0).output();
    let out = text(&out.unwrap());
    assert!(out.contains("[a] proxy"), "{out}");
}
