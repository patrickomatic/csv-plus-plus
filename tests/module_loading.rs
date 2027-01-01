#![allow(clippy::unwrap_used)]

mod common;
use common::*;
use std::fs;
use std::process::Command;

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
