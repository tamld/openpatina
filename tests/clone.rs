//! A repository that comes with decision files, on a machine that has never seen it.

mod common;

use common::{Home, run_in, text};

#[test]
fn a_fresh_clone_is_told_about_its_decision_files() {
    let h = Home::new("clone");
    let repo = h.0.join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::create_dir_all(repo.join("adr")).unwrap();
    std::fs::write(repo.join(".recall.json"), r#"{"project": "shop", "decisions": "adr"}"#).unwrap();
    let head = "title: Queue in SQLite\napplies_when: [one server]\nstatus: active\nproject: shop";
    std::fs::write(repo.join("adr/D-20260101-queue.md"), format!("---\n{head}\n---\n")).unwrap();
    let data = h.0.join("data");
    let before = text(&run_in(&repo, &data, &["guide"], ""));
    assert!(before.contains("1 decision file") && before.contains("recall import adr --project shop"), "{before}");
    std::fs::create_dir(repo.join("adr/D-20260102-folder.md")).unwrap();
    std::fs::write(repo.join(".recall.json"), r#"{"project": "my $(shop)", "decisions": "adr"}"#).unwrap();
    let odd = text(&run_in(&repo, &data, &["guide"], ""));
    let safe = if cfg!(windows) { "--project <name>" } else { "--project 'my $(shop)'" };
    assert!(odd.contains("1 decision file is") && odd.contains(safe), "{odd}");
    std::fs::write(repo.join(".recall.json"), r#"{"project": "shop", "decisions": "adr"}"#).unwrap();
    assert!(run_in(&repo, &data, &["import", "adr", "--project", "shop"], "").status.success());
    assert!(!text(&run_in(&repo, &data, &["guide"], "")).contains("recall import"));
}
