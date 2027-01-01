//! Tests LCOV parsing, report merging, and line filtering with tracefile fixtures.

use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, BufRead, BufReader, Write},
    iter::FromIterator,
    path::{Path, PathBuf},
};

use indoc::{formatdoc, indoc};
use lcov::{
    Reader, Record, Report,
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
fn is_identical_parse() {
    fn execute() -> Result<(), Error> {
        for entry in glob::glob(FIXTURE_GLOB)? {
            let file = File::open(entry?)?;
            let reader = BufReader::new(file);
            for line in reader.lines() {
                let line = line?;
                let rec = line.parse::<Record>()?;
                assert_eq!(line, rec.to_string());
            }
        }
        Ok(())
    }

    execute().expect("error");
}

#[test]
fn is_identical_reader() {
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
fn is_identical_report() {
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
fn report_recomputes_coverage_totals() {
    let input = indoc! {"
        SF:example.c
        FNDA:1,first
        FNDA:2,second
        FNDA:0,third
        BRDA:1,0,0,1
        BRDA:1,0,1,2
        BRDA:1,0,2,0
        BRDA:1,0,3,-
        DA:1,1
        DA:2,2
        DA:3,0
        FNH:0
        BRH:0
        LH:0
        end_of_record
    "};
    let report = Report::from_reader(Reader::new(input.as_bytes())).unwrap();
    let totals = report
        .into_records()
        .filter(|record| {
            matches!(
                record,
                Record::FunctionsFound { .. }
                    | Record::FunctionsHit { .. }
                    | Record::BranchesFound { .. }
                    | Record::BranchesHit { .. }
                    | Record::LinesFound { .. }
                    | Record::LinesHit { .. }
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        totals,
        [
            Record::FunctionsFound { found: 3 },
            Record::FunctionsHit { hit: 2 },
            Record::BranchesFound { found: 4 },
            Record::BranchesHit { hit: 2 },
            Record::LinesFound { found: 3 },
            Record::LinesHit { hit: 2 },
        ],
    );
}

#[test]
fn merge_report() {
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
fn parse_report_merges_duplicate_sections() {
    // Reproduces the section overwrite in https://github.com/gifnksm/lcov/issues/264.
    let input = indoc! {"
        TN:test
        SF:foo.c
        DA:1,2
        DA:2,1
        end_of_record
        TN:test
        SF:foo.c
        DA:1,3
        end_of_record
    "};
    let expected = indoc! {"
        TN:test
        SF:foo.c
        DA:1,5
        DA:2,1
        end_of_record
    "};

    let report = Report::from_reader(Reader::new(input.as_bytes())).expect("parse report");
    let expected = Report::from_reader(Reader::new(expected.as_bytes())).expect("parse expected");
    assert_eq!(report, expected);
}

#[test]
fn merge_report_saturates_line_count() {
    // Reproduces the line count overflow in https://github.com/gifnksm/lcov/issues/247.
    let input = formatdoc! {
        "
            TN:
            SF:a.rs
            DA:1,{}
            end_of_record
        ",
        u64::MAX,
    };
    let increment = indoc! {
        "
            TN:
            SF:a.rs
            DA:1,1
            end_of_record
        ",
    };
    let expected = Report::from_reader(Reader::new(input.as_bytes())).expect("parse report");
    let increment =
        Report::from_reader(Reader::new(increment.as_bytes())).expect("parse increment");

    let mut report = expected.clone();
    report.merge(increment).expect("merge reports");

    check_report_same(report, expected);
}

#[test]
fn merge_report_saturates_branch_count() {
    // Reproduces the branch count overflow in https://github.com/gifnksm/lcov/issues/247.
    let input = formatdoc! {
        "
            TN:
            SF:a.rs
            BRDA:1,0,0,{}
            end_of_record
        ",
        u64::MAX,
    };
    let increment = indoc! {
        "
            TN:
            SF:a.rs
            BRDA:1,0,0,1
            end_of_record
        "
    };
    let expected = Report::from_reader(Reader::new(input.as_bytes())).expect("parse report");
    let increment =
        Report::from_reader(Reader::new(increment.as_bytes())).expect("parse increment");

    let mut report = expected.clone();
    report.merge(increment).expect("merge reports");

    check_report_same(report, expected);
}

#[test]
fn merge_report_saturates_function_count() {
    let input = formatdoc! {
        "
            TN:
            SF:a.rs
            FN:1,f
            FNDA:{},f
            end_of_record
        ",
        u64::MAX,
    };
    let increment = indoc! {
        "
            TN:
            SF:a.rs
            FN:1,f
            FNDA:1,f
            end_of_record
        "
    };
    let expected = Report::from_reader(Reader::new(input.as_bytes())).expect("parse report");
    let increment =
        Report::from_reader(Reader::new(increment.as_bytes())).expect("parse increment");

    let mut report = expected.clone();
    report.merge(increment).expect("merge reports");

    check_report_same(report, expected);
}

#[test]
fn parse_report_preserves_function_count_before_definition() {
    // Reproduces the function count reset in https://github.com/gifnksm/lcov/issues/265.
    let input = indoc! {"
        SF:foo.c
        FNDA:7,foo
        FN:1,foo
        end_of_record
    "};

    let report = Report::from_reader(Reader::new(input.as_bytes())).expect("parse report");
    let function_data = report
        .into_records()
        .find(|record| matches!(record, Record::FunctionData { .. }));

    assert_eq!(
        function_data,
        Some(Record::FunctionData {
            name: "foo".into(),
            count: 7,
        })
    );
}

#[test]
fn parse_report_saturates_duplicate_function_counts() {
    let input = formatdoc! {
        "
            TN:
            SF:a.rs
            FN:1,f
            FNDA:{},f
            FNDA:2,f
            end_of_record
        ",
        u64::MAX - 1,
    };

    let report = Report::from_reader(Reader::new(input.as_bytes())).expect("parse report");
    let function_data = report
        .into_records()
        .find(|record| matches!(record, Record::FunctionData { .. }));

    assert_eq!(
        function_data,
        Some(Record::FunctionData {
            name: "f".into(),
            count: u64::MAX,
        })
    );
}

#[test]
fn line_filter() {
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

#[test]
fn report_ignores_blank_lines() {
    let input = "\
SF:./lib/solargraph/rails/annotations/class.rb

BRF:0
BRH:0
end_of_record
";
    let expected_input = "\
SF:./lib/solargraph/rails/annotations/class.rb
BRF:0
BRH:0
end_of_record
";

    let report = Report::from_reader(Reader::new(input.as_bytes())).expect("parse report");
    let expected =
        Report::from_reader(Reader::new(expected_input.as_bytes())).expect("parse report");

    assert_eq!(report, expected);
}
