use crate::Report;

mod merge;
mod output;
mod parse;

fn render(report: Report) -> String {
    use std::fmt::Write as _;

    let mut output = String::new();
    for record in report.into_records() {
        writeln!(output, "{record}").unwrap();
    }
    output
}
