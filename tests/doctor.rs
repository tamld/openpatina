//! `recall doctor` with stand-ins for the clients (`examples/fake_client.rs`) and a user folder of its own.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{Temp, text};

const CLIENTS: [&str; 3] = ["claude", "codex", "opencode"];

struct Machine(Temp);
impl Machine {
    fn new(clients: &[&str]) -> Self {
        let t = Temp::new();
        for folder in ["bin", "claude", "codex", "xdg/opencode", "user/.claude", "user/work/.git"] {
            std::fs::create_dir_all(t.0.join(folder)).unwrap();
        }
        let built = Path::new(env!("CARGO_BIN_EXE_recall"));
        let end = std::env::consts::EXE_SUFFIX;
        for client in clients {
            let fake = built.with_file_name("examples").join(format!("fake_client{end}"));
            std::fs::copy(fake, t.0.join(format!("bin/{client}{end}"))).unwrap();
        }
        Self(t)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.0.join(name)
    }
    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.file(name), text).unwrap();
    }
    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.file(name)).unwrap()
    }
    fn doctor(&self, args: &[&str], fake: &str) -> (bool, String) {
        self.doctor_on(&self.file("bin"), args, fake)
    }
    fn doctor_on(&self, path: &Path, args: &[&str], fake: &str) -> (bool, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_recall"))
            .arg("doctor")
            .args(args)
            .current_dir(self.file("user/work"))
            .env("PATH", path)
            .env("LOCALAPPDATA", self.file("user/local"))
            .env("HOME", self.file("user"))
            .env("USERPROFILE", self.file("user"))
            .env("CLAUDE_CONFIG_DIR", self.file("claude"))
            .env("CODEX_HOME", self.file("codex"))
            .env("XDG_CONFIG_HOME", self.file("xdg"))
            .env("RECALL_HOME", self.file("data"))
            .env("FAKE", fake)
            .output()
            .unwrap();
        (out.status.success(), text(&out))
    }
    /// Every file with its content, without the memory itself.
    fn files(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let (mut folders, mut files) = (vec![self.0.0.clone()], Vec::new());
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() && !path.ends_with("data") && !path.ends_with("bin") {
                    folders.push(path);
                } else if path.is_file() {
                    files.push((path.clone(), std::fs::read(path).unwrap()));
                }
            }
        }
        files.sort();
        files
    }
}

#[test]
fn it_only_looks_then_adds_and_the_second_time_changes_nothing() {
    let m = Machine::new(&CLIENTS);
    let before = m.files();
    let (ok, out) = m.doctor(&[], "");
    assert!(!ok && out.matches("WRONG  MCP server: not in the settings").count() == 3, "{out}");
    assert_eq!(m.files(), before, "without --fix nothing may change");

    let (ok, out) = m.doctor(&["--fix"], "");
    assert!(ok && out.matches("added  MCP server").count() == 3, "{out}");
    let fixed = m.files();
    let (ok, out) = m.doctor(&["--fix"], "");
    assert!(ok && !out.contains("added"), "{out}");
    assert_eq!(m.files(), fixed, "a second run may change nothing");
}

#[test]
fn what_was_there_stays() {
    let m = Machine::new(&["codex"]);
    m.write("codex/config.toml", r#"{"servers":{"other":{"name":"other","enabled":true}}}"#);
    let old = "# My rules\r\nNo emoji.";
    m.write("codex/AGENTS.md", old);
    let (ok, out) = m.doctor(&["--fix"], "");
    assert!(ok, "{out}");
    assert!(m.read("codex/config.toml").contains(r#""other""#));
    let now = m.read("codex/AGENTS.md");
    assert!(now.starts_with(old) && now.contains("\r\n<!-- openpatina: start -->\r\n"), "{now:?}");
    assert!(!now.replace("\r\n", "").contains('\n'), "one kind of line end: {now:?}");
    assert_eq!(m.read("codex/AGENTS.md.before-openpatina-1"), old);
    assert!(m.file("codex/config.toml.before-openpatina-1").exists());
}

#[test]
fn another_entry_is_named_and_neither_started_nor_replaced() {
    let m = Machine::new(&["codex"]);
    for (command, args, enabled, says) in [
        ("gone", r#"["mcp"]"#, true, "no such program"),
        ("codex", r#"["mcp"]"#, true, "another program"),
        (env!("CARGO_BIN_EXE_recall"), r#"["rm", "x"]"#, true, "with other words"),
        (env!("CARGO_BIN_EXE_recall"), r#"["mcp"]"#, false, "switched off"),
    ] {
        let command = serde_json::to_string(command).unwrap();
        let entry = format!(
            r#"{{"servers":{{"openpatina":{{"name":"openpatina","enabled":{enabled},"transport":{{"command":{command},"args":{args}}}}}}}}}"#
        );
        m.write("codex/config.toml", &entry);
        let (ok, out) = m.doctor(&["--fix"], "");
        assert!(!ok && out.contains(says), "{says}: {out}");
        assert_eq!(m.read("codex/config.toml"), entry);
    }
}

#[test]
fn trouble_of_a_client_is_not_hidden() {
    let m = Machine::new(&["codex"]);
    let (ok, out) = m.doctor(&["--fix"], "fails");
    assert!(!ok && out.contains("settings are locked"), "{out}");
    let (ok, out) = m.doctor(&["--fix"], "forgets");
    assert!(!ok && out.contains("said that it added the server, but it is not there"), "{out}");
    m.write("codex/config.toml", "not readable");
    let (ok, out) = m.doctor(&[], "");
    assert!(!ok && out.contains("mcp list --json failed"), "{out}");
    let (ok, out) = m.doctor(&["--client", "opencode"], "");
    assert!(!ok && out.contains("not installed"), "{out}");
}

#[test]
fn a_new_file_does_not_hide_the_one_that_opencode_reads_instead() {
    let m = Machine::new(&["opencode"]);
    m.write("user/.claude/CLAUDE.md", "Be kind.\n");
    let (ok, out) = m.doctor(&["--fix"], "");
    assert!(!ok && out.contains("would hide it"), "{out}");
    assert!(!m.file("xdg/opencode/AGENTS.md").exists());
    assert_eq!(m.read("user/.claude/CLAUDE.md"), "Be kind.\n");
}

#[test]
fn a_file_that_is_not_utf8_is_left_alone() {
    let m = Machine::new(&["codex"]);
    std::fs::write(m.file("codex/AGENTS.md"), b"\xff\xfeN\0o\0").unwrap();
    let (ok, out) = m.doctor(&["--fix"], "");
    assert!(!ok && out.contains("not UTF-8"), "{out}");
    assert_eq!(std::fs::read(m.file("codex/AGENTS.md")).unwrap(), b"\xff\xfeN\0o\0");
}

#[test]
fn codex_does_not_pass_on_where_the_memory_is() {
    let m = Machine::new(&["codex"]);
    let (ok, out) = m.doctor(&["--fix"], "");
    assert!(ok && m.read("codex/config.toml").contains("RECALL_HOME"), "{out}");
    let mut settings: serde_json::Value = serde_json::from_str(&m.read("codex/config.toml")).unwrap();
    settings["servers"]["openpatina"]["transport"]["env"] = serde_json::Value::Null;
    m.write("codex/config.toml", &settings.to_string());
    let (ok, out) = m.doctor(&["--json"], "");
    let out: serde_json::Value = serde_json::from_str(&out).unwrap();
    let text = out["clients"][1]["checks"][0]["text"].as_str().unwrap();
    assert!(!ok && out["ok"] == false && text.contains("uses another memory"), "{out}");
}

#[cfg(unix)]
#[test]
fn a_link_on_the_path_is_kept_and_a_file_that_cannot_run_is_no_client() {
    let m = Machine::new(&["codex"]);
    let link = m.file("bin/recall");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_recall"), &link).unwrap();
    m.write("bin/opencode", "notes");
    let (ok, out) = m.doctor(&["--fix"], "");
    assert!(ok && out.contains("opencode: not installed"), "{out}");
    assert!(m.read("codex/config.toml").contains(&*link.to_string_lossy()));
}

#[cfg(windows)]
#[test]
fn the_settings_get_the_name_when_it_is_on_the_path() {
    let m = Machine::new(&["codex"]);
    let folder = Path::new(env!("CARGO_BIN_EXE_recall")).parent().unwrap();
    let path = std::env::join_paths([m.file("bin"), folder.to_owned()]).unwrap();
    let (ok, out) = m.doctor_on(path.as_ref(), &["--fix"], "");
    assert!(ok && m.read("codex/config.toml").contains(r#""command":"recall""#), "{out}");
}
