//! Utility commands to operate and analyze LCOV trace file at blazingly fast.

mod support;

use std::{path::PathBuf, process};

use clap::Parser;
use lcov::{Report, report::ParseOptions};

#[derive(Debug, clap::Parser)]
#[clap(about = "Merges LCOV tracefiles")]
struct Opt {
    /// Disables validation such as checksum checking
    #[arg(long = "loose")]
    loose: bool,

    /// LCOV tracefiles to merge
    #[arg(name = "FILE")]
    files: Vec<PathBuf>,
}

fn run(opt: &Opt) -> Result<(), Box<dyn std::error::Error>> {
    let mut merged_report = Report::new();

    let parse_options = if opt.loose {
        ParseOptions::LOOSE
    } else {
        ParseOptions::CHECK_CONSISTENCY
    };

    for path in &opt.files {
        let report = Report::from_file_with_options(path, &parse_options)?;
        merged_report.merge_with_options(report, &parse_options.merge_options)?;
    }

    for rec in merged_report.into_records() {
        println!("{rec}");
    }

    Ok(())
}

fn main() {
    if support::generate_docs::<Opt>(env!("CARGO_BIN_NAME")).unwrap_or_else(|error| {
        eprintln!("{error}");
        process::exit(1);
    }) {
        return;
    }

    let opt = Opt::parse();
    if let Err(e) = run(&opt) {
        eprintln!("{e}");
        process::exit(1);
    }
}
