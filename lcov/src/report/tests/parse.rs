use indoc::{formatdoc, indoc};

use crate::{
    Record, Report,
    report::{ParseError, ParseOptions},
};

#[test]
fn combines_coverage_from_duplicate_sections() {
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

    let report = input.parse::<Report>().expect("parse report");
    let expected = expected.parse::<Report>().expect("parse expected");
    assert_eq!(report, expected);
}

#[test]
fn preserves_function_count_when_fnda_precedes_fn() {
    // Reproduces the function count reset in https://github.com/gifnksm/lcov/issues/265.
    let input = indoc! {"
        SF:foo.c
        FNDA:7,foo
        FN:1,foo
        end_of_record
    "};

    let report = input.parse::<Report>().expect("parse report");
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
fn saturates_repeated_function_counts_within_section() {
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

    let report = input.parse::<Report>().expect("parse report");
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
fn rejects_malformed_function_groups() {
    let parse = |records| format!("SF:foo.c\n{records}\nend_of_record\n").parse::<Report>();
    assert!(matches!(
        parse("FNA:4,1,foo"),
        Err(ParseError::UnknownFunctionLeader { index: 4 })
    ));
    assert!(matches!(
        parse("FNL:4,1\nFNL:4,2"),
        Err(ParseError::DuplicateFunctionLeader { index: 4 })
    ));
    assert!(matches!(
        parse("FNL:4,1"),
        Err(ParseError::MissingFunctionAlias { index: 4 })
    ));
}

#[test]
fn uses_existing_count_overflow_policy() {
    let input = format!(
        "SF:foo.c\nFNL:1,1\nFNA:1,{},foo\nFNA:1,1,foo\nend_of_record",
        u64::MAX
    );
    assert!(matches!(
        Report::from_str_with_options(&input, &ParseOptions::STRICT),
        Err(ParseError::FunctionCountOverflow)
    ));
    let report: Report = input.parse().unwrap();
    let section = report.sections.values().next().unwrap();
    assert_eq!(section.function_groups[&1].aliases["foo"], u64::MAX);
}
