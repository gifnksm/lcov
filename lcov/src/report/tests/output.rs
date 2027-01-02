use indoc::indoc;

use crate::{Record, Report, report::tests::render};

#[test]
fn recomputes_function_branch_and_line_totals() {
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
    let report = input.parse::<Report>().unwrap();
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
