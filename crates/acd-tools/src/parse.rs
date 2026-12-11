//! Small text-parsing helpers shared by the tool parsers.

use crate::settings::ScanRule;

/// Parse a Fortran-style real (`1.5D+03`, `1.5E-3`, `1.5+03`).
pub fn fnum(tok: &str) -> Option<f64> {
    let t = tok.trim().trim_end_matches([',', ';']);
    if t.is_empty() {
        return None;
    }
    if let Ok(v) = t.parse::<f64>() {
        return v.is_finite().then_some(v);
    }
    let u = t.replace(['D', 'd'], "E");
    if let Ok(v) = u.parse::<f64>() {
        return v.is_finite().then_some(v);
    }
    // "1.5-03" style: sign of exponent without the letter
    let b = u.as_bytes();
    for i in 1..b.len() {
        if (b[i] == b'-' || b[i] == b'+') && b[i - 1].is_ascii_digit() {
            let s = format!("{}E{}", &u[..i], &u[i..]);
            if let Ok(v) = s.parse::<f64>() {
                return v.is_finite().then_some(v);
            }
        }
    }
    None
}

/// First number found after `after` (case-insensitive) in `line`.
pub fn number_after(line: &str, after: &str) -> Option<f64> {
    let pos = line.to_lowercase().find(&after.to_lowercase())?;
    let rest = &line[pos + after.len()..];
    rest.split(|c: char| c.is_whitespace() || c == '=' || c == ':')
        .filter(|t| !t.is_empty())
        .find_map(fnum)
}

/// Apply scan rules to a log: the last matching line of each rule wins.
pub fn scan_log(log: &[String], rules: &[ScanRule]) -> Vec<(String, f64)> {
    let mut out = vec![];
    for r in rules {
        if let Some(v) = log.iter().rev().find_map(|l| number_after(l, &r.after)) {
            out.push((r.name.clone(), v));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers() {
        assert_eq!(fnum("1.5D+03"), Some(1500.0));
        assert_eq!(fnum("2.5-03"), Some(0.0025));
        assert_eq!(fnum("abc"), None);
        assert_eq!(number_after("  CLtot =  0.512 foo", "cltot"), Some(0.512));
        assert_eq!(number_after("x: 3", "y"), None);
    }
}
