use crate::{
    Report,
    report::section::{self, branch, function, line},
};

fn report_with_section(value: section::Value) -> Report {
    let key = section::Key {
        test_name: String::new(),
        source_file: "a.rs".into(),
    };
    Report {
        sections: [(key, value)].into(),
    }
}

#[test]
fn saturates_line_count_on_overflow() {
    // Reproduces the line count overflow in https://github.com/gifnksm/lcov/issues/247.
    let report_with_count = |count| {
        report_with_section(section::Value {
            lines: [(
                line::Key { line: 1 },
                line::Value {
                    count,
                    checksum: None,
                },
            )]
            .into(),
            ..Default::default()
        })
    };

    let expected = report_with_count(u64::MAX);
    let mut report = expected.clone();
    report.merge(report_with_count(1)).expect("merge reports");

    assert_eq!(report, expected);
}

#[test]
fn saturates_branch_count_on_overflow() {
    // Reproduces the branch count overflow in https://github.com/gifnksm/lcov/issues/247.
    let report_with_count = |count| {
        report_with_section(section::Value {
            branches: [(
                branch::Key {
                    line: 1,
                    block: 0,
                    branch: 0,
                },
                branch::Value { taken: Some(count) },
            )]
            .into(),
            ..Default::default()
        })
    };

    let expected = report_with_count(u64::MAX);
    let mut report = expected.clone();
    report.merge(report_with_count(1)).expect("merge reports");

    assert_eq!(report, expected);
}

#[test]
fn saturates_function_count_on_overflow() {
    let report_with_count = |count| {
        report_with_section(section::Value {
            functions: [(
                function::Key { name: "f".into() },
                function::Value {
                    start_line: Some(1),
                    count,
                },
            )]
            .into(),
            ..Default::default()
        })
    };

    let expected = report_with_count(u64::MAX);
    let mut report = expected.clone();
    report.merge(report_with_count(1)).expect("merge reports");

    assert_eq!(report, expected);
}
