//! Minimal JSON helpers (no external crates).
use crate::nucleo::{Hotel, Result_};

pub fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}
fn field_bool(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    match obj.find(&pat) {
        Some(i) => obj[i + pat.len()..].trim_start().strip_prefix(':')
            .map(|r| r.trim_start().starts_with("true")).unwrap_or(false),
        None => false,
    }
}

/// Parse {"hotels":[{...}, ...]} (also accepts a bare array).
pub fn parse_hotels(input: &str) -> Result<Vec<Hotel>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Hotel {
                                name,
                                nightly: field_num(obj, "nightly").ok_or("missing nightly")?,
                                fees: field_num(obj, "fees").unwrap_or(0.0),
                                tax_pct: field_num(obj, "tax_pct").unwrap_or(0.0),
                                distance_km: field_num(obj, "distance_km").unwrap_or(0.0),
                                rating: field_num(obj, "rating").unwrap_or(0.0),
                                breakfast: field_bool(obj, "breakfast"),
                                free_cancel_days: field_num(obj, "free_cancel_days").unwrap_or(-1.0) as i64,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no hotels found".into()); }
    Ok(out)
}

fn pairs_json(pairs: &[(String, String)]) -> String {
    let items: Vec<String> = pairs.iter()
        .map(|(k, v)| format!("[\"{}\",\"{}\"]", escape(k), escape(v))).collect();
    format!("[{}]", items.join(","))
}

pub fn result_json(r: &Result_) -> String {
    let cards: Vec<String> = r.cards.iter().map(|c| {
        let flags: Vec<String> = c.flags.iter().map(|f| format!("\"{}\"", f)).collect();
        format!("{{\"name\":\"{}\",\"score\":{},\"price\":{},\"headline\":\"{}\",\"metrics\":{},\"flags\":[{}]}}",
            escape(&c.name), c.score, c.price, escape(&c.headline), pairs_json(&c.metrics), flags.join(","))
    }).collect();
    format!("{{\"agente\":\"ara1819\",\"cards\":[{}],\"checklist\":[],\"extra\":{},\"summary\":{{\"count\":{},\"best\":\"{}\",\"avg_score\":{}}}}}",
        cards.join(","), pairs_json(&r.extra), r.cards.len(), escape(&r.best), r.avg_score)
}
