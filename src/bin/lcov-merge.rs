//! Utility commands to operate and analyze LCOV trace file at blazingly fast.

use std::{path::PathBuf, process};

use clap::Parser;
use lcov::Report;

#[derive(Debug, clap::Parser)]
#[clap(about = "Merges LCOV tracefiles")]
struct Opt {
    /// Disables varidation such as checksum checking
    #[arg(long = "loose")]
    loose: bool,

    /// LCOV tracefiles to merge
    #[arg(name = "FILE")]
    files: Vec<PathBuf>,
}

fn run(opt: &Opt) -> Result<(), Box<dyn std::error::Error>> {
    let mut merged_report = Report::new();

    for path in &opt.files {
        let report = Report::from_file(path)?;
        if opt.loose {
            merged_report.merge_lossy(report);
        } else {
            merged_report.merge(report)?;
        }
    }

    for rec in merged_report.into_records() {
        println!("{rec}");
    }

    Ok(())
}

fn main() {
    let opt = Opt::parse();
    if let Err(e) = run(&opt) {
        eprintln!("{e}");
        process::exit(1);
    }
}
