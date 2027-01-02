use super::{Record, Record::*};

fn check_parse_ok(s: &str, rec: &Record) {
    assert_eq!(s.parse::<Record>().unwrap(), *rec);
    assert_eq!(format!("{s}\n").parse::<Record>().unwrap(), *rec);
    assert_eq!(format!("{s}\r\n").parse::<Record>().unwrap(), *rec);
    assert_eq!(rec.to_string(), s);
}

#[test]
fn test_name() {
    fn check_ok(s: &str) {
        check_parse_ok(&format!("TN:{s}"), &TestName { name: s.into() });
    }
    check_ok("foo");
    check_ok("foo:bar");
    check_ok("foo:bar,baz");
}

#[test]
fn source_file() {
    fn check_ok(s: &str) {
        check_parse_ok(&format!("SF:{s}"), &SourceFile { path: s.into() });
    }
    check_ok("/foo/bar/baz");
    check_ok("C:/foo/bar/baz");
    check_ok(r"C:\foo\bar\baz");
}

#[test]
fn function_name() {
    fn check_ok(name: &str, line: u32) {
        check_parse_ok(
            &format!("FN:{line},{name}"),
            &FunctionName {
                name: name.into(),
                start_line: line,
            },
        );
    }
    check_ok("hogehoge", 3);
    check_ok("3,5", 1);
}

#[test]
fn function_data() {
    fn check_ok(name: &str, count: u64) {
        check_parse_ok(
            &format!("FNDA:{count},{name}"),
            &FunctionData {
                name: name.into(),
                count,
            },
        );
    }
    check_ok("hogehoge", 12345);
    check_ok("hoge,hoge", 98765);
}

#[test]
fn function_leader_and_alias() {
    for (line, end_line) in [("FNL:3,10", None), ("FNL:3,10,18", Some(18))] {
        check_parse_ok(
            line,
            &FunctionLeader {
                index: 3,
                start_line: 10,
                end_line,
            },
        );
    }
    check_parse_ok(
        "FNA:3,12,foo<int, char>",
        &FunctionAlias {
            index: 3,
            count: 12,
            name: "foo<int, char>".into(),
        },
    );
    for input in [
        "FNL:3",
        "FNL:3,10,no",
        "FNL:3,10,18,20",
        "FNA:3,12",
        "FNA:3,12,",
        "FNA:3,no,foo",
    ] {
        assert!(input.parse::<Record>().is_err(), "{input}");
    }
}

#[test]
fn functions_found_hit() {
    fn check_ok(n: u32) {
        check_parse_ok(&format!("FNF:{n}"), &FunctionsFound { found: n });
        check_parse_ok(&format!("FNH:{n}"), &FunctionsHit { hit: n });
    }
    check_ok(0);
    check_ok(100);
    check_ok(u32::MAX);
}

#[test]
fn branch_data() {
    fn check_ok(line: u32, block: u32, branch: u32, taken: Option<u64>) {
        let s = if let Some(taken) = taken {
            format!("BRDA:{line},{block},{branch},{taken}")
        } else {
            format!("BRDA:{line},{block},{branch},-")
        };
        check_parse_ok(
            &s,
            &BranchData {
                line,
                block,
                branch,
                taken,
            },
        );
    }
    check_ok(10, 20, 30, Some(40));
    check_ok(100, 200, 300, None);
}

#[test]
fn branches_found_hit() {
    fn check_ok(n: u32) {
        check_parse_ok(&format!("BRF:{n}"), &BranchesFound { found: n });
        check_parse_ok(&format!("BRH:{n}"), &BranchesHit { hit: n });
    }
    check_ok(0);
    check_ok(100);
    check_ok(u32::MAX);
}

#[test]
fn line_data() {
    fn check_ok(line: u32, count: u64, checksum: Option<String>) {
        let s = if let Some(ref checksum) = checksum {
            format!("DA:{line},{count},{checksum}")
        } else {
            format!("DA:{line},{count}")
        };
        check_parse_ok(
            &s,
            &LineData {
                line,
                count,
                checksum,
            },
        );
    }
    check_ok(10, 20, None);
    check_ok(u32::MAX, u64::MAX, Some("hogehoge".into()));
    check_ok(u32::MAX, u64::MAX, Some("foo,bar,baz".into()));
}

#[test]
fn lines_found_hit() {
    fn check_ok(n: u32) {
        check_parse_ok(&format!("LF:{n}"), &LinesFound { found: n });
        check_parse_ok(&format!("LH:{n}"), &LinesHit { hit: n });
    }
    check_ok(0);
    check_ok(100);
    check_ok(u32::MAX);
}

#[test]
fn end_of_record() {
    check_parse_ok("end_of_record", &EndOfRecord);
}
