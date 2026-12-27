//! Load simulation with real processes, one per agent session.
//!
//!   load seed <dir> <records>
//!   load run  <dir> <sessions> <seconds> <write percent> [pause ms] [kill]
//!
//! Text is synthetic with a natural word distribution (few common, many rare words).
//! `pause` is the average time a session waits between two operations, 0 for none.
//! `kill` stops half of the sessions without warning, to test for lost data.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use agent_recall::Result;
use agent_recall::engine::Engine;
use agent_recall::record::{Record, Scope};

const VOCABULARY: f64 = 60_000.0;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Word rank by a log-uniform draw, close to the distribution of real text.
    fn word(&mut self, from: f64, to: f64) -> String {
        let rank = (from.ln() + self.unit() * (to.ln() - from.ln())).exp() as u64;
        let mut n = rank.wrapping_mul(2_654_435_761) % 4_000_037;
        let mut w = String::new();
        for _ in 0..4 {
            w.push(b"bcdfghklmnprstvz"[(n % 16) as usize] as char);
            w.push(b"aeiou"[(n / 16 % 5) as usize] as char);
            n /= 80;
        }
        w
    }
    fn words(&mut self, n: usize) -> String {
        (0..n).map(|_| self.word(1.0, VOCABULARY)).collect::<Vec<_>>().join(" ")
    }
    fn record(&mut self, id: String) -> Record {
        Record {
            id,
            kind: ["knowledge", "decision", "event", "event"][(self.next() % 4) as usize].into(),
            title: self.words(7),
            body: self.words(60),
            project: format!("p{:02}", self.next() % 50),
            ..Record::default()
        }
    }
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize| a.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let dir = Path::new(a.get(1).ok_or("usage: load seed|run <dir> ...")?);
    match a[0].as_str() {
        "seed" => seed(dir, num(2)),
        "run" => run(dir, num(2), num(3), num(4), num(5), a.get(6).is_some()),
        "worker" => worker(dir, num(2), num(3), num(4), num(5)),
        other => Err(format!("unknown command: {other}").into()),
    }
}

fn seed(dir: &Path, n: u64) -> Result<()> {
    let mut e = Engine::open(dir)?;
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let t = Instant::now();
    let mut done = 0;
    while done < n {
        let batch: Vec<Record> = (done..(done + 20_000).min(n)).map(|i| rng.record(format!("seed-{i}"))).collect();
        done += batch.len() as u64;
        e.store.put(&batch)?;
    }
    let stored = t.elapsed();
    let t = Instant::now();
    e.refresh(Duration::from_secs(600))?;
    println!("seed records={n} store_s={:.1} index_s={:.1}", stored.as_secs_f64(), t.elapsed().as_secs_f64());
    Ok(())
}

/// One session. Prints `kind micros [id]` per operation, `lost` for an own write it cannot find.
fn worker(dir: &Path, no: u64, seconds: u64, write_pct: u64, pause: u64) -> Result<()> {
    let t = Instant::now();
    let mut e = Engine::open(dir)?;
    let mut out = std::io::stdout().lock();
    writeln!(out, "open {}", t.elapsed().as_micros())?;
    let run = std::process::id();
    let mut rng = Rng(u64::from(run) << 20 | (no + 1));
    let (start, mut i) = (Instant::now(), 0);
    while start.elapsed() < Duration::from_secs(seconds) {
        i += 1;
        std::thread::sleep(Duration::from_micros(rng.next() % (pause * 2000 + 1)));
        if rng.next() % 100 < write_pct {
            let mut r = rng.record(format!("w-{run}-{i}"));
            let mark = format!("mark{run}x{i}");
            r.body = format!("{} {mark}", r.body);
            let t = Instant::now();
            e.put(std::slice::from_ref(&r))?;
            writeln!(out, "write {} {}", t.elapsed().as_micros(), r.id)?;
            out.flush()?;
            let t = Instant::now();
            let found = e.ask(&mark, &Scope::default(), 5)?;
            writeln!(out, "own {}", t.elapsed().as_micros())?;
            if !found.hits.iter().any(|(_, x)| x.id == r.id) {
                writeln!(out, "lost {}", r.id)?;
            }
            continue;
        }
        let (kind, q, scope) = match rng.next() % 3 {
            0 => ("rare", format!("{} {}", rng.word(2000.0, 20000.0), rng.word(2000.0, 20000.0)), Scope::default()),
            n => {
                let q = (0..4).map(|_| rng.word(10.0, 400.0)).collect::<Vec<_>>().join(" ");
                let project = if n == 1 { String::new() } else { format!("p{:02}", rng.next() % 50) };
                (if n == 1 { "broad" } else { "scoped" }, q, Scope { project, ..Scope::default() })
            }
        };
        let t = Instant::now();
        e.ask(&q, &scope, 5)?;
        writeln!(out, "{kind} {}", t.elapsed().as_micros())?;
    }
    Ok(())
}

fn run(dir: &Path, sessions: u64, seconds: u64, write_pct: u64, pause: u64, kill: bool) -> Result<()> {
    let before = Engine::open(dir)?.store.count()?;
    let exe = std::env::current_exe()?;
    let mut readers = Vec::new();
    for no in 0..sessions {
        let mut child = Command::new(&exe)
            .arg("worker")
            .arg(dir)
            .args([no, seconds, write_pct, pause].map(|n| n.to_string()))
            .stdout(Stdio::piped())
            .spawn()?;
        let out = child.stdout.take().ok_or("no stdout")?;
        readers.push(std::thread::spawn(move || {
            let killer = (kill && no % 2 == 0).then(|| {
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(1000 + no * 97 % (seconds * 700)));
                    let _ = child.kill();
                    child.wait().is_ok()
                })
            });
            let lines: Vec<String> = BufReader::new(out).lines().map_while(std::io::Result::ok).collect();
            (lines, killer.map(|k| k.join().unwrap_or(false)))
        }));
    }
    let mut lines = Vec::new();
    let mut killed = 0;
    for r in readers {
        let (l, k) = r.join().map_err(|_| "reader failed")?;
        lines.extend(l);
        killed += u64::from(k.unwrap_or(false));
    }
    println!(
        "sessions={sessions} seconds={seconds} write_pct={write_pct} pause_ms={pause} killed={killed} records_before={before}"
    );
    for kind in ["open", "rare", "broad", "scoped", "write", "own"] {
        let mut v: Vec<u64> = lines
            .iter()
            .filter_map(|l| {
                let mut p = l.split(' ');
                (p.next() == Some(kind)).then(|| p.next()?.parse().ok()).flatten()
            })
            .collect();
        if v.is_empty() {
            continue;
        }
        v.sort_unstable();
        let at = |p: usize| v[(v.len() * p / 100).min(v.len() - 1)] as f64 / 1000.0;
        println!(
            "{kind:<7} n={:<7} per_s={:<7} p50={:<8.2} p95={:<8.2} p99={:<8.2} max={:.2} ms",
            v.len(),
            v.len() as u64 / seconds,
            at(50),
            at(95),
            at(99),
            at(100)
        );
    }
    let count = |k: &str| lines.iter().filter(|l| l.starts_with(k)).count();
    let e = Engine::open(dir)?;
    let t = Instant::now();
    let behind = e.refresh(Duration::from_secs(60))?;
    let (mut missing, mut unfound, mut n) = (0, 0, 0);
    for id in lines.iter().filter(|l| l.starts_with("write ")).filter_map(|l| l.split(' ').nth(2)) {
        n += 1;
        if e.store.by_id(id)?.is_none() {
            missing += 1;
            continue;
        }
        let mark = id.replacen("w-", "mark", 1).replacen('-', "x", 1);
        if !e.ask(&mark, &Scope::default(), 5)?.hits.iter().any(|(_, r)| r.id == id) {
            unfound += 1;
        }
    }
    println!(
        "own_write_not_found_at_once={} | after: confirmed={n} missing={missing} not_searchable={unfound} behind={behind} check_s={:.1}",
        count("lost "),
        t.elapsed().as_secs_f64()
    );
    Ok(())
}
