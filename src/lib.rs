use std::io::{self, BufRead, Write};

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeSpec {
    /// 1-based inclusive start
    pub start: usize,
    /// 1-based inclusive end (None means through end of line)
    pub end: Option<usize>,
}

impl RangeSpec {
    pub fn contains(&self, one_based_index: usize) -> bool {
        if one_based_index < self.start {
            return false;
        }
        match self.end {
            Some(e) => one_based_index <= e,
            None => true,
        }
    }
}

/// Parses POSIX cut range lists such as "1,3-5", "2-", "-4", or whitespace-separated "1 2".
pub fn parse_ranges(spec: &str) -> Result<Vec<RangeSpec>, String> {
    let mut ranges = Vec::new();
    for token in spec
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
    {
        if let Some((left, right)) = token.split_once('-') {
            let start = if left.is_empty() {
                1
            } else {
                left.parse::<usize>()
                    .map_err(|_| format!("invalid range start: '{token}'"))?
            };
            let end = if right.is_empty() {
                None
            } else {
                Some(
                    right
                        .parse::<usize>()
                        .map_err(|_| format!("invalid range end: '{token}'"))?,
                )
            };
            if start == 0 || end.is_some_and(|e| e == 0 || e < start) {
                return Err(format!("invalid decreasing or zero range: '{token}'"));
            }
            ranges.push(RangeSpec { start, end });
        } else {
            let idx = token
                .parse::<usize>()
                .map_err(|_| format!("invalid field index: '{token}'"))?;
            if idx == 0 {
                return Err("fields are numbered from 1".to_string());
            }
            ranges.push(RangeSpec {
                start: idx,
                end: Some(idx),
            });
        }
    }
    if ranges.is_empty() {
        return Err("empty field specification".to_string());
    }
    Ok(ranges)
}

#[derive(Debug, Clone)]
pub struct CutOptions {
    pub delimiter: char,
    pub ranges: Vec<RangeSpec>,
    pub only_delimited: bool,
}

pub fn cut_stream<R: BufRead, W: Write>(
    mut reader: R,
    writer: &mut W,
    opts: &CutOptions,
) -> io::Result<()> {
    let mut line = String::new();
    let delim_str = opts.delimiter.to_string();

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }

        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if !trimmed.contains(opts.delimiter) {
            if !opts.only_delimited {
                writeln!(writer, "{trimmed}")?;
            }
            continue;
        }

        let mut first = true;
        for (idx, field) in trimmed.split(opts.delimiter).enumerate() {
            let one_based = idx + 1;
            if opts.ranges.iter().any(|r| r.contains(one_based)) {
                if !first {
                    writer.write_all(delim_str.as_bytes())?;
                }
                writer.write_all(field.as_bytes())?;
                first = false;
            }
        }
        writer.write_all(b"\n")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_mixed_ranges() {
        let r = parse_ranges("1,3-4,7-").unwrap();
        assert_eq!(r.len(), 3);
        assert!(r[0].contains(1));
        assert!(r[1].contains(4));
        assert!(r[2].contains(99));
    }

    #[test]
    fn extracts_csv_columns() {
        let input = "a,b,c,d\n1,2,3,4\nno_delim\n";
        let opts = CutOptions {
            delimiter: ',',
            ranges: parse_ranges("1,3").unwrap(),
            only_delimited: false,
        };
        let mut out = Vec::new();
        cut_stream(Cursor::new(input), &mut out, &opts).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "a,c\n1,3\nno_delim\n");
    }

    #[test]
    fn suppresses_non_delimited_lines_when_s_enabled() {
        let input = "a\tb\tc\nplain_line\n";
        let opts = CutOptions {
            delimiter: '\t',
            ranges: parse_ranges("2").unwrap(),
            only_delimited: true,
        };
        let mut out = Vec::new();
        cut_stream(Cursor::new(input), &mut out, &opts).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "b\n");
    }
}
