//! Two agents that change the same thing at the same moment. Each test here was seen to fail
//! with the lock in `Engine::exclusive` taken out.

mod common;

use common::{Temp, decision};
use openpatina::engine::Engine;
use openpatina::record::{Record, Scope};
use openpatina::{decide, facts, import, uses};

/// Runs `f` in threads that start together, each with its own engine on the same data folder,
/// which takes the same locks as separate processes.
fn together<T: Send>(t: &Temp, n: usize, f: impl Fn(usize, &mut Engine) -> T + Sync) -> Vec<T> {
    let start = std::sync::Barrier::new(n);
    std::thread::scope(|s| {
        let run = |i| {
            let (f, start) = (&f, &start);
            s.spawn(move || {
                let mut e = t.engine();
                start.wait();
                f(i, &mut e)
            })
        };
        (0..n).map(run).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect()
    })
}

#[test]
fn of_many_agents_with_the_same_decision_exactly_one_wins() {
    for _ in 0..10 {
        let t = Temp::new();
        let mine = |i: usize| openpatina::decision::Decision {
            reason: format!("agent {i}"),
            ..decision("Use SQLite for the queue")
        };
        let done = together(&t, 8, |i, e| decide::record(e, &mine(i), None).map(|r| (i, r.body)));
        let won: Vec<_> = done.into_iter().flatten().collect();
        assert_eq!(won.len(), 1, "more than one agent was told that its decision is stored");
        let kept = t.engine().store.decisions("").unwrap();
        assert!(kept.len() == 1 && kept[0].body.contains(&format!("agent {}", won[0].0)), "the winner was overwritten");
    }
}

#[test]
fn of_many_agents_with_the_same_fact_exactly_one_wins() {
    for _ in 0..10 {
        let t = Temp::new();
        let mine = |i: usize| Record { title: "Port 80".into(), body: format!("agent {i}"), ..Record::default() };
        let done = together(&t, 8, |i, e| facts::add(e, mine(i)).map(|r| r.body));
        let won: Vec<_> = done.into_iter().flatten().collect();
        let e = t.engine();
        let kept = e.ask("port", &Scope::default(), 5).unwrap().hits;
        assert!(won.len() == 1 && kept.len() == 1 && kept[0].1.body == won[0], "{won:?}");
    }
}

#[test]
fn an_import_never_removes_a_decision_that_is_being_written() {
    let t = Temp::new();
    let folder = t.0.join("d");
    std::fs::create_dir_all(&folder).unwrap();
    let folder = folder.canonicalize().unwrap(); // as the program does; removal compares full paths
    // Enough notes that the import is still reading when the decisions arrive.
    for i in 0..400 {
        std::fs::write(folder.join(format!("note{i}.md")), "text ".repeat(400)).unwrap();
    }
    let names = ["alpha", "bravo", "cedar", "delta", "ember", "frost", "grape", "hazel"];
    together(&t, 9, |i, e| {
        for word in names {
            if i == 8 {
                // Checked here, because the next import would repair the damage and hide it.
                assert_eq!(
                    import::import(e, &folder, "").unwrap().removed,
                    0,
                    "a new decision was taken for a removed file"
                );
            } else {
                decide::record(e, &decision(&format!("{word}{i} {}", names[i])), Some(&folder)).ok();
            }
        }
    });
    let files = std::fs::read_dir(&folder)
        .unwrap()
        .filter(|f| f.as_ref().unwrap().file_name().to_string_lossy().starts_with("D-"))
        .count();
    assert!(files >= 8);
    assert_eq!(t.engine().store.decisions("").unwrap().len(), files);
}

#[test]
fn results_reported_while_a_decision_is_replaced_all_survive() {
    for _ in 0..20 {
        let t = Temp::new();
        let folder = t.0.join("d");
        let old = decide::record(&mut t.engine(), &decision("Use SQLite for the queue"), Some(&folder)).unwrap().id;
        together(&t, 8, |i, e| {
            if i == 0 {
                let mut next = decision("Use Redis for the queue");
                (next.supersedes, next.supersedes_reason) = (old.clone(), "was_wrong".into());
                decide::record(e, &next, Some(&folder)).unwrap();
            } else {
                uses::used(e, &old, "failed", &format!("trouble {i}"), "t").unwrap();
            }
        });
        let text = std::fs::read_to_string(folder.join(format!("{old}.md"))).unwrap();
        assert!((1..8).all(|i| text.contains(&format!("trouble {i}"))) && text.contains("was_wrong"), "{text}");
        assert_eq!(text.matches("## History").count(), 1);
    }
}
