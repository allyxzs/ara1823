//! Minimal JSON helpers (no external crates): extract fields from crossing objects.
use crate::nucleo::{Crossing, Input};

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
    if end == 0 { return None; }
    rest[..end].parse().ok()
}

/// Parse {"vehicle_height_m":..,"crossings":[{...}, ...]}.
pub fn parse_input(input: &str) -> Result<Input, String> {
    let vehicle_height_m = field_num(input, "vehicle_height_m").ok_or("missing vehicle_height_m")?;
    let vehicle_length_m = field_num(input, "vehicle_length_m").ok_or("missing vehicle_length_m")?;
    let arrive_port_min = field_num(input, "arrive_port_min").ok_or("missing arrive_port_min")?;
    let mut crossings = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 { start = Some(i); }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            crossings.push(Crossing {
                                name,
                                depart_min: field_num(obj, "depart_min").ok_or("missing depart_min")?,
                                duration_min: field_num(obj, "duration_min").ok_or("missing duration_min")?,
                                checkin_lead_min: field_num(obj, "checkin_lead_min").ok_or("missing checkin_lead_min")?,
                                deck_height_m: field_num(obj, "deck_height_m").ok_or("missing deck_height_m")?,
                                deck_length_m: field_num(obj, "deck_length_m").ok_or("missing deck_length_m")?,
                                fare: field_num(obj, "fare").ok_or("missing fare")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if crossings.is_empty() {
        return Err("no crossings found".into());
    }
    Ok(Input { vehicle_height_m, vehicle_length_m, arrive_port_min, crossings })
}
