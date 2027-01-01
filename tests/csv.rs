//! CSV is nice for testing certain language features because we can compare the output easily and
//! don't have to deal with things like APIs or binary formats.
//!
#![allow(clippy::unwrap_used)]

mod common;
use common::*;

#[test]
fn input_delimiter_does_not_change_csv_output() {
    let setup = Setup::from_str(
        "input_delimiter",
        "csv",
        "price := 5\n---\n\"Tea | coffee\" | [[var=q]] | =q * price",
    );
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_csvpp"))
        .args(["--delimiter", "|", "-o"])
        .arg(&setup.output_path)
        .arg(&setup.input_path)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(setup.read_output(), "Tea | coffee,,=(B1 * 5)\n");
}

#[test]
fn trailing_tab_after_code_section_preserves_empty_cell() {
    let mut setup = Setup::from_str("trailing_tab", "csv", "---\na\tb\t\n");
    setup.compiler.config.delimiter = '\t';
    assert_eq!(setup.compile().unwrap().read_output(), "a,b,\n");
}

#[test]
fn changing_the_delimiter_reparses_cached_input() {
    let mut setup = Setup::from_str("delimiter_cache", "csv", "a|b\tc\td");
    for (delimiter, width) in [(',', 1), ('|', 2), ('\t', 3), (',', 1)] {
        setup.compiler.config.delimiter = delimiter;
        let module = setup.compiler.compile().unwrap();
        assert_eq!(module.spreadsheet.rows.first().unwrap().cells.len(), width);
    }
}

#[test]
fn imported_files_use_the_same_delimiter_even_with_a_cache() {
    // A pipe after a closing quote is invalid with the default delimiter.
    let dep = Setup::from_str("delimited_dep", "csv", "\"a\"|b");
    let mut setup = Setup::from_str(
        "delimited_main",
        "csv",
        "use integration_test_delimited_dep\n---\nmain",
    );

    setup.compiler.config.delimiter = '|';
    setup.compiler.compile().unwrap();
    assert!(dep.input_path.with_extension("csvpo").is_file());
    setup.compiler.config.delimiter = ',';
    assert!(setup.compiler.compile().is_err());
}

#[test]
fn write_no_code_section() {
    assert_eq!(
        Setup::from_str(
            "write_no_code_section",
            "csv",
            r#"
---
foo,bar,baz
"#,
        )
        .compile()
        .unwrap()
        .read_output(),
        "foo,bar,baz\n"
    );
}

#[test]
fn write_string() {
    assert_eq!(
        Setup::from_str(
            "write_string",
            "csv",
            r#"
foo := "1"
bar := "quoted ""string"""
---
foo,bar,baz,=foo,=bar
"#,
        )
        .compile()
        .unwrap()
        .read_output(),
        r#"foo,bar,baz,"=""1""","=""quoted ""string"""""
"#
    );
}

#[test]
fn write_variable() {
    assert_eq!(
        Setup::from_str(
            "write_variable",
            "csv",
            r#"
foo := 1
---
foo,bar,baz,=foo
"#,
        )
        .compile()
        .unwrap()
        .read_output(),
        r"foo,bar,baz,=1
"
    );
}

#[test]
fn write_expand() {
    assert_eq!(
        Setup::from_str(
            "write_expand",
            "csv",
            r#"
commission_charge := 0.65 # the broker charges $0.65 a contract/share

fees := commission_charge * D
profit := (B * C) - fees

---
![[text=bold halign=center]]Date   ,[[t=b]] Purchase ,Price  ,Quantity ,Profit     ,Fees
![[fill=2]]                        ,[[text=bold]]    ,       ,         ,"=profit"  ,"=fees"
"#,
        )
        .compile()
        .unwrap()
        .read_output(),
        "Date,Purchase,Price,Quantity,Profit,Fees
,,,,=((B * C) - (0.65 * D)),=(0.65 * D)
,,,,=((B * C) - (0.65 * D)),=(0.65 * D)
"
    );
}

#[test]
fn odd_row_widths() {
    assert_eq!(
        Setup::from_str(
            "odd_row_widths",
            "csv",
            r#"
var1 := 42

var2 := var1 + 5

fn funky_fun(a, b) a + b

---
[[var=a1]]A1,foo,bar
![[fill=10]],bar,=var2
foo
[[lock]]test,
![[lock]]test1,test2,test3,
"#,
        )
        .compile()
        .unwrap()
        .read_output(),
        "A1,foo,bar,
,bar,=(42 + 5),
,bar,=(42 + 5),
,bar,=(42 + 5),
,bar,=(42 + 5),
,bar,=(42 + 5),
,bar,=(42 + 5),
,bar,=(42 + 5),
,bar,=(42 + 5),
,bar,=(42 + 5),
,bar,=(42 + 5),
foo,,,
test,,,
test1,test2,test3,
"
    );
}
