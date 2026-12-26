use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::process::ExitCode;

use clap::Parser;
use cli_cut::{CutOptions, cut_stream, parse_ranges};

#[derive(Parser, Debug)]
#[command(
    name = "cli-cut",
    version,
    about = "Remove sections from each line of files or stdin"
)]
struct Cli {
    /// Select only these fields (e.g. -f1,3-5 or -f"1 2")
    #[arg(short = 'f', long = "fields", required = true)]
    fields: String,

    /// Use DELIM instead of TAB for field delimiter
    #[arg(short = 'd', long = "delimiter", default_value_t = '\t')]
    delimiter: char,

    /// Do not print lines not containing delimiters
    #[arg(short = 's', long = "only-delimited")]
    only_delimited: bool,

    /// Input files (reads stdin when omitted or '-')
    files: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let ranges = match parse_ranges(&cli.fields) {
        Ok(r) => r,
        Err(msg) => {
            eprintln!("cli-cut: {msg}");
            return ExitCode::FAILURE;
        }
    };

    let opts = CutOptions {
        delimiter: cli.delimiter,
        ranges,
        only_delimited: cli.only_delimited,
    };

    let inputs = if cli.files.is_empty() {
        vec!["-".to_string()]
    } else {
        cli.files
    };
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());
    let mut had_error = false;

    for path in &inputs {
        let res = if path == "-" {
            let stdin = io::stdin();
            cut_stream(stdin.lock(), &mut writer, &opts)
        } else {
            File::open(path).and_then(|f| cut_stream(BufReader::new(f), &mut writer, &opts))
        };

        if let Err(err) = res {
            if err.kind() == io::ErrorKind::BrokenPipe {
                return ExitCode::SUCCESS;
            }
            eprintln!("cli-cut: {path}: {err}");
            had_error = true;
        }
    }

    let _ = writer.flush();
    if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
