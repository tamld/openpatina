//! One line per id. A required last line makes a cut between two complete records visible.

use std::io::{BufRead, Write};

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::record::{Record, clean_tags};
use crate::uses::{EFFECTS, Event};

pub(super) const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub(super) enum Line {
    OpenPatina { version: u32 },
    Record { record: Box<Record>, uses: Vec<Event> },
    History { id: String, uses: Vec<Event> },
    End { records: usize, uses: usize },
}

impl Line {
    pub fn write(&self, out: &mut impl Write) -> Result<()> {
        serde_json::to_writer(&mut *out, self)?;
        out.write_all(b"\n")?;
        Ok(())
    }
}

/// Check twice on the same open file. The second pass must also be safe if the file changed.
pub(super) fn read(
    mut input: impl BufRead,
    mut take: impl FnMut(&str, Option<&Record>, &[Event]) -> Result<()>,
) -> Result<()> {
    let mut buf = String::new();
    let (mut records, mut count) = (0, 0);
    let (mut last_record, mut last_history) = (String::new(), String::new());
    for n in 1.. {
        buf.clear();
        input.read_line(&mut buf)?;
        if !buf.ends_with('\n') {
            return Err(format!("line {n}: incomplete export, take a fresh copy").into());
        }
        let line: Line = serde_json::from_str(&buf).map_err(|e| format!("line {n}: {e}, check the export"))?;
        if n == 1 {
            match line {
                Line::OpenPatina { version: VERSION } => continue,
                Line::OpenPatina { version } => {
                    return Err(format!("unknown export version {version}, expected {VERSION}").into());
                }
                _ => return Err("expected a header from recall export".into()),
            }
        }
        let (id, events, previous, record) = match &line {
            Line::Record { record, uses } => {
                let links = record.links.iter().map(|l| (&l.rel, &l.to));
                if !last_history.is_empty()
                    || record.kind.is_empty()
                    || clean_tags(&record.tags) != record.tags
                    || !links.is_sorted_by(|a, b| a < b)
                {
                    return Err(format!("line {n}: invalid record or links, check the export").into());
                }
                records += 1;
                (&record.id, uses, &mut last_record, Some(record.as_ref()))
            }
            Line::History { id, uses } if !uses.is_empty() => (id, uses, &mut last_history, None),
            Line::End { records: r, uses } if records == *r && count == *uses && input.fill_buf()?.is_empty() => {
                return Ok(());
            }
            _ => return Err(format!("line {n}: unexpected line or wrong totals, check the export").into()),
        };
        if id <= previous {
            return Err(format!("line {n}: missing, repeated or unordered id, check the export").into());
        }
        previous.clone_from(id);
        for e in events {
            if !crate::clock::is_date(&e.day) || !EFFECTS.contains(&e.effect.as_str()) || e.note.trim().is_empty() {
                return Err(format!("line {n}: invalid use, check the export").into());
            }
        }
        count += events.len();
        take(id, record, events)?;
    }
    unreachable!()
}
