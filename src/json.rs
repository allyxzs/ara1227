//! Minimal JSON helpers (no external crates): parse line/shift objects.
use crate::nucleo::LineShift;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"lines":[{...}, ...]} (also accepts a bare array).
pub fn parse_lines(input: &str) -> Result<Vec<LineShift>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(line) = field_str(obj, "line") {
                            out.push(LineShift {
                                line,
                                shift: field_str(obj, "shift").ok_or("missing shift")?,
                                planned_minutes: field_num(obj, "planned_minutes")
                                    .ok_or("missing planned_minutes")?,
                                downtime_minutes: field_num(obj, "downtime_minutes")
                                    .ok_or("missing downtime_minutes")?,
                                ideal_rate: field_num(obj, "ideal_rate")
                                    .ok_or("missing ideal_rate")?,
                                produced: field_num(obj, "produced").ok_or("missing produced")?,
                                good: field_num(obj, "good").ok_or("missing good")?,
                                target: field_num(obj, "target").ok_or("missing target")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no lines found".into());
    }
    Ok(out)
}
