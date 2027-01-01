use indoc::{formatdoc, indoc};

use crate::{Record, Report};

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
