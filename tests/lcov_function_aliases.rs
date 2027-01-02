//! Exercises LCOV 2.2 function groups through both CLI entry points.

use std::process::Command;

#[test]
fn preserves_function_aliases_in_both_commands() {
    for exe in [
        env!("CARGO_BIN_EXE_lcov-merge"),
        env!("CARGO_BIN_EXE_lcov-filter"),
    ] {
        let output = Command::new(exe)
            .arg("lcov/tests/fixtures/report.function-aliases.info")
            .output()
            .expect("run LCOV command");
        assert!(
            output.status.success(),
            "{exe}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let output = String::from_utf8(output.stdout).unwrap();
        assert_eq!(
            output.lines().collect::<Vec<_>>().join("\n"),
            "\
TN:test
SF:foo.c
FNL:0,1,5
FNA:0,2,foo
FNA:0,0,foo<int, char>
FNL:1,9
FNA:1,0,bar
FNF:2
FNH:1
DA:1,2
LF:1
LH:1
end_of_record
TN:test
SF:other.c
FNL:0,20
FNA:0,7,baz
FNF:1
FNH:1
end_of_record"
        );
    }
}
