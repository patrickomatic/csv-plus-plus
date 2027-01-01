#![allow(clippy::unwrap_used)]

mod common;
use common::*;
use std::fs;
use std::process::Command;
use std::{thread, time};

#[test]
fn cached_modules_follow_the_current_loader_root() {
    let dir = std::env::temp_dir().join(format!("csvpp-cache-{}", rand::random::<u64>()));
    let project = dir.join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("main.csvpp"), "use dep\n---\n=answer").unwrap();
    fs::write(project.join("dep.csvpp"), "answer := 42\n---\n").unwrap();

    for (cwd, input) in [(&project, "main.csvpp"), (&dir, "project/main.csvpp")] {
        let output = Command::new(env!("CARGO_BIN_EXE_csvpp"))
            .current_dir(cwd)
            .args(["-o", "out.csv", input])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(fs::read_to_string(cwd.join("out.csv")).unwrap(), "=42\n");
        assert!(project.join("main.csvpo").is_file());
        assert!(project.join("dep.csvpo").is_file());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn module_loading_and_variable_shadowing() {
    assert_fixture_compiles_eq(
        "module_loader/main",
        "defined_in_file1,=22,should be 22
defined_in_file2,=defined_in_file2,should not resolve
function_in_file1(1 * 2),=(1 * 44),should be 1 * 44
another_defined_in_file1,=555,should be shadowed to be 555
",
    );
}

#[test]
#[ignore = "requires cache timing and filesystem state that are not stable in normal test runs"]
fn module_loading_invalidate_cache() {
    let ten_millis = time::Duration::from_millis(10);

    // we keep around each result so it doesn't get cleaned up and file removed
    dbg!("Writing the first file");
    let _s1 = compile_str("module_loading_invalidate_cache", "foo := 1\n---\n=foo");
    thread::sleep(ten_millis);
    dbg!(Command::new("ls").args(["-l"]).output().unwrap());

    dbg!("Writing the second file");
    let _s2 = compile_str("module_loading_invalidate_cache", "foo := 2\n---\n=foo");
    thread::sleep(ten_millis);
    dbg!(Command::new("ls").args(["-l"]).output().unwrap());

    dbg!("Writing the third file");
    let s3 = compile_str("module_loading_invalidate_cache", "foo := 3\n---\n=foo");
    thread::sleep(ten_millis);
    dbg!(Command::new("ls").args(["-l"]).output().unwrap());

    assert_eq!(s3.unwrap().read_output(), "=3\n");
}
