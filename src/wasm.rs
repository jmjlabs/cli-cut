use std::io::Cursor;

use wasm_bindgen::prelude::*;

use crate::{CutOptions, cut_stream, parse_ranges};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Extracts delimited columns according to POSIX cut range syntax.
#[wasm_bindgen]
pub fn run_cut(input: &str, fields: &str, delimiter: &str, only_delimited: bool) -> String {
    let ranges = match parse_ranges(fields) {
        Ok(r) => r,
        Err(e) => {
            return format!("{\"ok\":false,\"error\":\"{}\"}", escape_json(&e));
        }
    };
    let delim = if delimiter == "\\t" || delimiter == "\t" {
        '\t'
    } else {
        delimiter.chars().next().unwrap_or('\t')
    };
    let opts = CutOptions {
        delimiter: delim,
        ranges,
        only_delimited,
    };
    let mut out = Vec::new();
    let _ = cut_stream(Cursor::new(input.as_bytes()), &mut out, &opts);
    let output = String::from_utf8_lossy(&out);
    format!(
        "{\"ok\":true,\"output\":\"{}\"}",
        escape_json(&output)
    )
}
