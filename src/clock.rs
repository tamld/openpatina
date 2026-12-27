//! Dates without a date library.

/// Today in UTC as `YYYY-MM-DD`.
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    date_of((secs / 86_400) as i64)
}

/// Days since 1970-01-01 to a date (Howard Hinnant's civil_from_days).
fn date_of(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{month:02}-{day:02}", yoe + era * 400 + i64::from(month <= 2))
}

pub fn is_date(s: &str) -> bool {
    let p: Vec<_> = s.split('-').collect();
    let num = |i: usize, len: usize| p[i].len() == len && p[i].bytes().all(|b| b.is_ascii_digit());
    p.len() == 3
        && num(0, 4)
        && num(1, 2)
        && num(2, 2)
        && (1..=12).contains(&p[1].parse().unwrap_or(0))
        && (1..=days_in(p[0].parse().unwrap_or(0), p[1].parse().unwrap_or(0))).contains(&p[2].parse().unwrap_or(0))
}

fn days_in(year: u32, month: u32) -> u32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::{date_of, is_date};

    #[test]
    fn known_days() {
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(11_016), "2000-02-29");
        assert_eq!(date_of(20_814), "2026-12-27");
        assert!(is_date("2026-12-27") && !is_date("2026-13-01") && !is_date("27/12/2026") && !is_date("2026-1-1"));
        assert!(is_date("2028-02-29") && !is_date("2027-02-29") && !is_date("2100-02-29") && !is_date("2026-04-31"));
    }
}
