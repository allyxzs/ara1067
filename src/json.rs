//! Minimal JSON helpers (no external crates): parse station objects, escape strings.
use crate::nucleo::Station;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => out.push(other),
            },
            _ => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

fn field_bool(obj: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Parse {"stations":[{...}, ...]} (also accepts a bare array).
pub fn parse_stations(input: &str) -> Result<Vec<Station>, String> {
    let mut out = Vec::new();
    let base = if input.trim_start().starts_with('{') { 1 } else { 0 };
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == base {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == base {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            let boardings = field_num(obj, "daily_boardings")
                                .ok_or("missing daily_boardings")?;
                            if boardings < 0.0 || boardings.fract() != 0.0 {
                                return Err(format!(
                                    "daily_boardings must be a non-negative integer in {}",
                                    name
                                ));
                            }
                            out.push(Station {
                                name,
                                line: field_str(obj, "line").ok_or("missing line")?,
                                zone: field_str(obj, "zone").ok_or("missing zone")?,
                                x: field_num(obj, "x").ok_or("missing x")?,
                                y: field_num(obj, "y").ok_or("missing y")?,
                                daily_boardings: boardings as u64,
                                accessible: field_bool(obj, "accessible")
                                    .ok_or("missing accessible")?,
                                interchange: field_bool(obj, "interchange")
                                    .ok_or("missing interchange")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no stations found".into());
    }
    Ok(out)
}
