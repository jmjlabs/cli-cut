# cli-cut

A POSIX-compatible Unix `cut` utility in Rust for delimiter-based field extraction (`-f`, `-d`, `-s`) over files and piped stdin.

---

## Architecture

```text
  -f "1,3-5"  --> [ parse_ranges() ] --> Vec<RangeSpec { start, end }>
                                                   |
  files / stdin -> [ BufRead line loop ] ----------+---> split(delimiter)
                                                               |
                                                               v
                                              Emit matching 1-based columns
                                              joined by delimiter -> BufWriter
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `RangeSpec` parser (`1,3-5`, `2-`, `-4`, `"1 2"`), `CutOptions`, and streaming line splitter. |
| `src/main.rs` | `clap` argument parsing (`-f`, `-d`, `-s`), multi-file dispatch, and buffered stdout. |
| `tests/cli.rs` | Integration tests for CSV/TSV extraction and stdin piping. |

---

## Design Decisions & Trade-Offs

- **Zero-Allocation Field Iteration:** Uses `str::split(delimiter).enumerate()` directly on a reused line `String` rather than collecting all columns into a `Vec<&str>` per row.
- **Flexible Range Syntax:** Supports both comma-separated (`-f1,2`) and whitespace-separated (`-f"1 2"`) specs, plus open-ended ranges (`-f3-`, `-f-2`).
- **POSIX Non-Delimited Line Semantics:** Lines lacking the delimiter pass through verbatim unless `-s` (`--only-delimited`) is specified.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N * R)` | `N` input bytes, `R` range predicates (typically 1–5). |
| Space Complexity | `O(L)` | Single reusable line buffer. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-cut -f2 sample.tsv
./target/release/cli-cut -d, -f1,3-4 data.csv
cat /etc/passwd | ./target/release/cli-cut -d: -f1,7

make test && make lint
```

---

## Key Engineering Learnings

- **1-Based CLI Indexing vs. 0-Based Rust Slices:** Converting indices explicitly via `let one_based = idx + 1` and rejecting `0` during parsing prevents off-by-one bugs.
- **CRLF Normalization:** Trimming both `\r` and `\n` via `trim_end_matches(&['\r', '\n'][..])` keeps output clean on Windows-formatted CSVs.
