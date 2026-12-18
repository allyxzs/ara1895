//! Minimal JSON helpers (no external crates).
pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
pub fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => { if let Some(n) = chars.next() { out.push(n); } }
            _ => out.push(c),
        }
    }
    None
}
pub fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}
/// Objects nested one level inside the top-level object/array.
pub fn nested_objects(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut prev = ' ';
    for (i, c) in input.char_indices() {
        if in_str {
            if c == '"' && prev != '\\' { in_str = false; }
        } else {
            match c {
                '"' => in_str = true,
                '{' => { if depth == 1 { start = Some(i); } depth += 1; }
                '}' => { depth -= 1; if depth == 1 { if let Some(s) = start.take() { out.push(input[s..=i].to_string()); } } }
                _ => {}
            }
        }
        prev = c;
    }
    out
}

use crate::nucleo::{plan, Farm, Summary};
pub fn parse_input(input: &str) -> Result<Summary, String> {
    let month = field_num(input, "month").unwrap_or(6.0) as u32;
    let mut farms = Vec::new();
    for obj in nested_objects(input) {
        if let Some(name) = field_str(&obj, "name") {
            farms.push(Farm {
                name,
                region: field_str(&obj, "region").unwrap_or_default(),
                country: field_str(&obj, "country").unwrap_or_default(),
                altitude_m: field_num(&obj, "altitude_m").ok_or("missing altitude_m")?,
                harvest_start: field_num(&obj, "harvest_start").ok_or("missing harvest_start")? as u32,
                harvest_end: field_num(&obj, "harvest_end").ok_or("missing harvest_end")? as u32,
                process: field_str(&obj, "process").unwrap_or_default(),
                visit_days: field_num(&obj, "visit_days").unwrap_or(1.0),
                cup_score: field_num(&obj, "cup_score").unwrap_or(80.0),
            });
        }
    }
    plan(&farms, month)
}
