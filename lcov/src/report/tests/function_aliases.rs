use crate::{
    Report,
    filter::LineNum,
    report::{ParseError, ParseOptions},
};

fn render(report: Report) -> String {
    use std::fmt::Write as _;

    let mut output = String::new();
    for record in report.into_records() {
        writeln!(output, "{record}").unwrap();
    }
    output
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
    assert!(render(input.parse().unwrap()).contains(&format!("FNA:0,{},foo\n", u64::MAX)));
}

#[test]
fn line_filter_keeps_all_aliases_in_a_group() {
    let input = include_str!("../../../tests/fixtures/report.function-aliases.info");
    let mut report: Report = input.parse().unwrap();
    let section = report.sections.values_mut().next().unwrap();
    let filter: LineNum = [3..4, 7..8].into_iter().collect();
    filter.apply(section);
    let names: Vec<_> = section.function_groups[&1]
        .aliases
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(names, ["foo", "foo<int, char>"]);
    assert_eq!(section.function_groups.len(), 1);

    let mut report: Report = input.parse().unwrap();
    let section = report.sections.values_mut().next().unwrap();
    let mut filter = LineNum::new();
    filter.insert(7..8);
    filter.apply(section);
    assert!(section.function_groups.is_empty());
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

#[test]
fn retains_ambiguous_legacy_count() {
    let input = "SF:foo.c\nFNL:0,1\nFNA:0,2,foo\nFNL:1,9\nFNA:1,3,foo\nFNDA:7,foo\nend_of_record\n";
    let report: Report = input.parse().unwrap();
    let section = report.sections.values().next().unwrap();
    assert_eq!(section.function_groups[&1].aliases["foo"], 2);
    assert_eq!(section.function_groups[&9].aliases["foo"], 3);
    assert_eq!(section.functions.values().next().unwrap().count, 7);
    let output = render(report.clone());
    assert!(output.contains("FNDA:7,foo\n"));
    assert_eq!(output.parse::<Report>().unwrap(), report);
}
