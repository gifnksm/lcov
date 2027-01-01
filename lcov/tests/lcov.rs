//! Tests LCOV parsing, report merging, and line filtering with tracefile fixtures.

use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, BufReader, Write},
    iter::FromIterator,
    path::{Path, PathBuf},
};

use lcov::{
    Reader, Report,
    filter::{FilterMap, LineNum},
};

const FIXTURE_DIR: &str = "./tests/fixtures";
const FIXTURE_GLOB: &str = "./tests/fixtures/*.info";

type Error = Box<dyn std::error::Error>;

fn open_fixture<P>(file: P) -> Result<Reader<BufReader<File>>, Error>
where
    P: AsRef<Path>,
{
    Ok(Reader::open_file(Path::new(FIXTURE_DIR).join(file))?)
}

fn check_report_same(report1: Report, report2: Report) {
    assert_eq!(report1, report2);
    for (rec1, rec2) in report1.into_records().zip(report2.into_records()) {
        assert_eq!(rec1, rec2);
    }
}

#[test]
fn reader_round_trips_fixture_text() {
    fn execute() -> Result<(), Error> {
        for entry in glob::glob(FIXTURE_GLOB)? {
            let input = fs::read_to_string(entry?)?;
            let reader = Reader::new(BufReader::new(input.as_bytes()));

            let mut output = vec![];
            for rec in reader {
                writeln!(output, "{}", rec?)?;
            }
            assert_eq!(input.as_bytes(), output.as_slice());
        }
        Ok(())
    }

    execute().expect("error");
}

#[test]
fn report_round_trips_through_records() {
    fn execute() -> Result<(), Error> {
        for entry in glob::glob(FIXTURE_GLOB)? {
            let reader = Reader::open_file(entry?)?;
            let records = reader.collect::<Result<Vec<_>, _>>()?;

            let report1 = Report::from_reader::<_, io::Error>(records.iter().cloned().map(Ok))?;
            let report2 =
                Report::from_reader::<_, io::Error>(report1.clone().into_records().map(Ok))?;

            check_report_same(report1, report2);
        }

        Ok(())
    }

    execute().expect("error");
}

#[test]
fn merges_fixtures_into_expected_report() {
    fn execute() -> Result<(), Error> {
        for merged_file in &["report_checksum.info", "report.info"] {
            let merged_file = PathBuf::from(merged_file);
            let init_file = merged_file.with_extension("init.info");
            let run_file = merged_file.with_extension("run.info");

            let merged = open_fixture(merged_file)?;
            let init = open_fixture(init_file)?;
            let run = open_fixture(run_file)?;

            let report1 = Report::from_reader(merged)?;

            let mut report2 = Report::new();
            report2.merge(Report::from_reader(init)?)?;
            report2.merge(Report::from_reader(run)?)?;

            check_report_same(report1, report2);
        }

        Ok(())
    }
    execute().expect("error");
}

#[test]
fn filters_fixture_report_by_source_line_ranges() {
    fn execute() -> Result<(), Error> {
        let mut filter = HashMap::new();
        filter.insert(
            PathBuf::from("/home/nksm/rhq/github.com/gifnksm/lcov/tests/fixtures/src/div.c"),
            LineNum::from_iter(std::iter::once(3..4)),
        );
        filter.insert(
            PathBuf::from("/home/nksm/rhq/github.com/gifnksm/lcov/tests/fixtures/src/fizzbuzz.c"),
            LineNum::from_iter([3..7, 14..u32::MAX].iter().cloned()),
        );
        filter.insert(
            PathBuf::from("/home/nksm/rhq/github.com/gifnksm/lcov/tests/fixtures/src/main.c"),
            LineNum::from_iter([12..16, 25..31].iter().cloned()),
        );

        let original = open_fixture("report.info")?;
        let mut original_report = Report::from_reader(original)?;
        original_report.sections.filter_map(|(key, mut value)| {
            filter.get(&key.source_file).and_then(|filter| {
                filter.apply(&mut value);
                if value.is_empty() {
                    None
                } else {
                    Some((key, value))
                }
            })
        });

        let filtered = open_fixture("report.filtered.info")?;
        let filtered_report = Report::from_reader(filtered)?;

        check_report_same(original_report, filtered_report);

        Ok(())
    }

    execute().expect("error");
}
