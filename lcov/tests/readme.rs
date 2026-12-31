//! Checks that the library README matches the output generated from the crate docs.

use std::{
    fs::{self, File},
    path::Path,
};

#[test]
fn test_readme_identical() {
    let mut source = File::open("src/lib.rs").expect("failed to open source file");
    let mut template = File::open("README.tpl").expect("failed to open template file");
    let options = cargo_readme::ReadmeOptions {
        add_title: true,
        add_badges: true,
        add_license: true,
        indent_headings: true,
        extract_from_comment: true,
    };
    let mut expected = cargo_readme::generate_readme(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &mut source,
        Some(&mut template),
        options,
    )
    .expect("failed to generate readme");
    expected.push('\n');

    let readme = fs::read_to_string("README.md").expect("failed to read README.md");
    for (l, r) in readme.lines().zip(expected.lines()) {
        assert_eq!(l, r);
    }
    assert_eq!(readme, expected);
}
