#![allow(clippy::unwrap_used)]

use std::{fs, path::PathBuf, process::Command};

struct Project(PathBuf);

impl Project {
    fn new(source: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("csvpp-{}", rand::random::<u64>()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("main.csvpp"), source).unwrap();
        Self(dir)
    }

    fn compile(&self, file: &str, options: &[&str]) {
        let result = Command::new(env!("CARGO_BIN_EXE_csvpp"))
            .current_dir(&self.0)
            .args(["main.csvpp", "-o", file])
            .args(options)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    fn csv(&self, options: &[&str]) -> String {
        self.compile("out.csv", options);
        fs::read_to_string(self.0.join("out.csv")).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn safe_csv_preserves_extra_rows_and_columns() {
    let p = Project::new("new,filled");
    fs::write(p.0.join("out.csv"), "old,,keep\nmore,user,data\n").unwrap();
    assert_eq!(p.csv(&["--safe"]), "old,filled,keep\nmore,user,data\n");
}

#[test]
fn offsets_move_generated_references_and_preserve_neighbors() {
    let p = Project::new("[[var=price]]5,=price");
    fs::write(p.0.join("out.csv"), "header\nkeep,,old,old\n").unwrap();
    assert_eq!(p.csv(&["-x", "2", "-y", "1"]), "header,,,\nkeep,,5,=C2\n");
}

#[test]
fn dotted_backups_keep_the_stem_and_are_unique() {
    let p = Project::new("new");
    let target = "budget.2026.csv";
    for _ in 0..2 {
        fs::write(p.0.join(target), "old").unwrap();
        p.compile(target, &["-b"]);
    }
    let mut count = 0;
    for entry in fs::read_dir(&p.0).unwrap() {
        let entry = entry.unwrap();
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("budget.2026-")
        {
            assert_eq!(fs::read_to_string(entry.path()).unwrap(), "old");
            count += 1;
        }
    }
    assert_eq!(count, 2);
    assert!(!p.0.join("budget.csv").exists());
}

#[test]
fn cached_key_values_are_per_invocation() {
    let p = Project::new("=price");
    assert_eq!(p.csv(&["-k", "price=1"]), "=1\n");
    assert_eq!(p.csv(&["-k", "price=2"]), "=2\n");
    assert_eq!(p.csv(&[]), "=price\n");
}

#[test]
fn refresh_direct_and_nested_imports() {
    let p = Project::new("use dep\n---\n=answer");
    let update = |name: &str, contents: &str| {
        let source = p.0.join(format!("{name}.csvpp"));
        fs::write(&source, contents).unwrap();
        // Make the cached file older even on filesystems with coarse timestamps.
        if let Ok(cache) = fs::File::options()
            .write(true)
            .open(source.with_extension("csvpo"))
        {
            cache.set_modified(std::time::UNIX_EPOCH).unwrap();
        }
    };
    update("dep", "answer := 42\n---\n");
    assert_eq!(p.csv(&[]), "=42\n");
    update("dep", "use leaf\nanswer := val\n---\n");
    update("leaf", "val := 43\n---\n");
    assert_eq!(p.csv(&[]), "=43\n");
    update("leaf", "val := 44\n---\n");
    fs::File::options()
        .write(true)
        .open(p.0.join("leaf.csvpp"))
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();
    assert_eq!(p.csv(&[]), "=44\n");
    update("main", "use dep\n---\n=answer + 1");
    assert_eq!(p.csv(&[]), "=(44 + 1)\n");
}

#[test]
fn excel_notes_and_validations_survive_shifted_writes() {
    let p = Project::new("[[note='A & B' validate=custom(TRUE)]]text");
    p.compile("out.xlsx", &[]);
    for _ in 0..2 {
        p.compile("out.xlsx", &["-x", "2", "-y", "1"]);
    }
    let book = umya_spreadsheet::reader::xlsx::read(p.0.join("out.xlsx")).unwrap();
    let sheet = book.sheet_by_name("main").unwrap();
    let notes = sheet.comments_to_hashmap();
    assert_eq!(sheet.comments().len(), 2);
    for (address, row, column) in [("A1", 0, 0), ("C2", 1, 2)] {
        let note = notes.get(address).unwrap();
        assert_eq!(note.text().text().unwrap().value(), "A & B");
        let data = note.shape().client_data();
        assert_eq!(data.comment_row_target().unwrap().value(), row);
        assert_eq!(data.comment_column_target().unwrap().value(), column);
        let anchor = note.anchor();
        assert!(anchor.left_column() < anchor.right_column());
        assert!(anchor.top_row() < anchor.bottom_row());
    }
    let rules = sheet.data_validations().unwrap().data_validation_list();
    assert_eq!(rules.len(), 2);
    for cell in ["A1", "C2"] {
        assert!(rules
            .iter()
            .any(|r| r.sequence_of_references().get_sqref() == cell));
    }
}

#[test]
fn offsets_shift_fill_ranges_beyond_the_default_fill_length() {
    let p = Project::new("=SUM(cost)\n![[f=2]][[var=cost]]5,=cost");
    assert!(p
        .csv(&["-x", "1", "-y", "1000"])
        .ends_with(",=SUM(B1002:B1003),\n,5,=B1002\n,5,=B1003\n"));
}

#[test]
fn malformed_input_leaves_the_destination_intact() {
    let p = Project::new("\"unterminated\nnext,row\n");
    let dest = p.0.join("out.csv");
    fs::write(&dest, "keep").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_csvpp"))
        .current_dir(&p.0)
        .args(["main.csvpp", "-o", "out.csv"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("Unterminated quoted field"));
    assert_eq!(fs::read_to_string(dest).unwrap(), "keep");
}

#[test]
fn alpha_colors_use_the_final_cell_fill_after_caching() {
    let p = Project::new("shade := [[color=#F008 fontcolor=00000080 border=all bordercolor=#00f0]]\n---\n![[#shade]]First,[[color=#000]]Second");
    assert_eq!(p.csv(&[]), "First,Second\n");
    p.compile("out.xlsx", &[]);
    let book = umya_spreadsheet::reader::xlsx::read(p.0.join("out.xlsx")).unwrap();
    let sheet = book.sheet_by_name("main").unwrap();
    let first = sheet.style("A1");
    assert_eq!(first.background_color().unwrap().argb_str(), "FFFF7777");
    assert_eq!(first.font().unwrap().color().argb_str(), "FF7F3B3B");
    assert_eq!(
        first
            .borders()
            .unwrap()
            .left_border()
            .color()
            .unwrap()
            .argb_str(),
        "FFFF7777"
    );
    assert_eq!(
        sheet.style("B1").font().unwrap().color().argb_str(),
        "FF000000"
    );
}

#[test]
fn excel_locks_are_selective_and_survive_offsets_and_safe_writes() {
    let p = Project::new("first,[[lock]]fixed,last\n![[l]]header,second");
    p.compile("out.xlsx", &["-x", "1", "-y", "1"]);
    fs::write(p.0.join("main.csvpp"), "left,[[lock]]skip,skip\nmore").unwrap();
    p.compile("out.xlsx", &["--safe", "-y", "1"]);
    let book = umya_spreadsheet::reader::xlsx::read(p.0.join("out.xlsx")).unwrap();
    let sheet = book.sheet_by_name("main").unwrap();
    assert!(sheet.sheet_protection().unwrap().sheet());
    for address in ["C2", "B3", "C3"] {
        assert!(
            sheet.style(address).protection().unwrap().locked(),
            "{address}"
        );
    }
    for address in ["A2", "B2", "D2", "A3"] {
        assert!(
            !sheet.style(address).protection().unwrap().locked(),
            "{address}"
        );
    }
    assert!(!sheet
        .column_dimension("Z")
        .unwrap()
        .style()
        .protection()
        .unwrap()
        .locked());
    fs::write(p.0.join("main.csvpp"), "edit").unwrap();
    p.compile("out.xlsx", &["-x", "2", "-y", "1"]);
    let book = umya_spreadsheet::reader::xlsx::read(p.0.join("out.xlsx")).unwrap();
    let sheet = book.sheet_by_name("main").unwrap();
    assert!(!sheet.style("C2").protection().unwrap().locked());
    assert!(sheet.style("B3").protection().unwrap().locked());
}

#[test]
fn multiple_syntax_errors_leave_output_and_cache_untouched() {
    let p = Project::new("price := 5 +\ntax := (0.08\n---\nTea,=1+,[[fontsize=999]]Total");
    let dest = p.0.join("out.csv");
    fs::write(&dest, "keep").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_csvpp"))
        .current_dir(&p.0)
        .args(["main.csvpp", "-o", "out.csv"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    let message = String::from_utf8_lossy(&result.stderr);
    for expected in [
        "On line 1",
        "On line 2",
        "cell B1",
        "cell C1",
        "Found 4 syntax errors.",
    ] {
        assert!(message.contains(expected), "{message}");
    }
    assert_eq!(fs::read_to_string(dest).unwrap(), "keep");
    assert!(!p.0.join("main.csvpo").exists());
}
