use crate::{
    Report,
    report::section::{self, branch, function, line},
    report::tests::render,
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

#[test]
fn merges_by_alias_with_section_local_indexes() {
    let input = include_str!("../../../tests/fixtures/report.function-aliases.info");
    let mut report: Report = input.parse().unwrap();
    let other = "\
TN:test
SF:foo.c
FNL:3,1
FNA:3,5,foo<int, char>
FNL:8,9
FNA:8,1,bar
end_of_record";
    report.merge(other.parse().unwrap()).unwrap();
    let legacy = "\
TN:test
SF:foo.c
FN:1,foo
FNDA:3,foo
end_of_record";
    report.merge(legacy.parse().unwrap()).unwrap();

    let section = report.sections.values().next().unwrap();
    assert_eq!(section.function_groups[&1].aliases["foo"], 5);
    let output = render(report.clone());
    assert!(output.contains("FNL:0,1,5\nFNA:0,5,foo\nFNA:0,5,foo<int, char>\n"));
    assert!(output.contains("FNL:1,9\nFNA:1,1,bar\nFNF:2\nFNH:2\n"));
    assert_eq!(output.parse::<Report>().unwrap(), report);
}

#[test]
fn retains_same_alias_in_distinct_groups() {
    let first = "
SF:foo.c
FNL:0,1,4
FNA:0,2,foo
FNL:1,9
FNA:1,7,foo
end_of_record
";
    let second = "
SF:foo.c
FNL:1,1
FNA:1,3,other_alias
end_of_record
";
    let mut report: Report = first.parse().unwrap();
    report.merge(second.parse().unwrap()).unwrap();
    let section = report.sections.values().next().unwrap();
    assert_eq!(section.function_groups[&1].aliases["foo"], 2);
    assert_eq!(section.function_groups[&1].aliases["other_alias"], 3);
    assert_eq!(section.function_groups[&1].end_line, Some(4));
    assert_eq!(section.function_groups[&9].aliases["foo"], 7);
    let output = render(report.clone());
    assert!(output.contains("FNF:2\nFNH:2\n"));
    assert_eq!(output.parse::<Report>().unwrap(), report);
}

#[test]
fn locates_legacy_count_when_the_alias_is_unique() {
    let count_only = "SF:foo.c\nFNDA:5,foo\nend_of_record\n";
    let legacy = "SF:foo.c\nFN:1,foo\nend_of_record\n";
    let modern = "SF:foo.c\nFNL:0,1\nFNA:0,2,foo\nend_of_record\n";

    for inputs in [[count_only, modern, legacy], [count_only, legacy, modern]] {
        let mut report = Report::new();
        for input in inputs {
            report.merge(input.parse().unwrap()).unwrap();
        }
        let section = report.sections.values().next().unwrap();
        assert_eq!(section.function_groups[&1].aliases["foo"], 7);
        assert!(section.functions.is_empty());
    }
}

#[test]
fn keeps_legacy_functions_after_failed_count_promotion() {
    use crate::report::{MergeError, MergeOptions};

    let input = format!(
        "SF:foo.c\nFN:1,foo\nFNDA:{},foo\nFN:5,z\nFNDA:9,z\nend_of_record\n",
        u64::MAX
    );
    let mut report: Report = input.parse().unwrap();
    let modern = "SF:foo.c\nFNL:0,1\nFNA:0,1,foo\nend_of_record\n";

    assert!(matches!(
        report.merge_with_options(modern.parse().unwrap(), &MergeOptions::STRICT),
        Err(MergeError::FunctionCountOverflow)
    ));
    let section = report.sections.values().next().unwrap();
    assert_eq!(section.functions.len(), 2);
    assert_eq!(
        section
            .functions
            .values()
            .map(|value| value.count)
            .collect::<Vec<_>>(),
        [u64::MAX, 9]
    );
}
