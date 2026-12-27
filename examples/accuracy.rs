//! Accuracy check: `accuracy <dir> <questions.tsv>`, one `question<TAB>expected id` per line.

use std::path::Path;

use agent_recall::Result;
use agent_recall::engine::Engine;
use agent_recall::record::Scope;

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let e = Engine::open(Path::new(&a[1]))?;
    let (mut n, mut first, mut five, mut rank_sum) = (0.0, 0.0, 0.0, 0.0);
    for line in std::fs::read_to_string(&a[2])?.lines() {
        let Some((q, want)) = line.split_once('\t') else { continue };
        let hits = e.ask(q, &Scope::default(), 10)?.hits;
        let at = hits.iter().position(|(_, r)| r.source.ends_with(want) || r.id.ends_with(want));
        n += 1.0;
        first += f64::from(at == Some(0));
        five += f64::from(at.is_some_and(|i| i < 5));
        rank_sum += at.map_or(0.0, |i| 1.0 / (i as f64 + 1.0));
        if at.is_none_or(|i| i >= 5) {
            println!("miss {:>4}  {q}  -> {want}", at.map_or("-".into(), |i| (i + 1).to_string()));
        }
    }
    println!("questions={n} first={:.0}% top5={:.0}% mrr={:.2}", first / n * 100.0, five / n * 100.0, rank_sum / n);
    Ok(())
}
