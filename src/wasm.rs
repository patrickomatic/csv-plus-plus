//! Browser bindings. A project consists only of the supplied strings.
use crate::target::{Csv, Excel, ExistingValues};
use crate::{Compiler, Config, Error, Module, ModuleLoader, Output, Result, SourceCode};
use std::{collections::HashMap, path::PathBuf};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn compile(
    source: &str,
    files: &str,
    delimiter: &str,
    excel: bool,
) -> std::result::Result<Vec<u8>, String> {
    render(source, files, delimiter, excel).map_err(|e| e.to_string())
}

fn render(source: &str, files: &str, delimiter: &str, excel: bool) -> Result<Vec<u8>> {
    let delimiter =
        crate::cli_args::parse_delimiter(delimiter).map_err(|msg| Error::InitError(msg.into()))?;
    let sources: HashMap<PathBuf, String> = serde_json::from_str(files)
        .map_err(|e| Error::InitError(format!("Invalid module files: {e}")))?;
    let input_filename = PathBuf::from("main.csvpp");
    let main = Module::parse(
        input_filename.clone().try_into()?,
        SourceCode::new(source, &input_filename),
        delimiter,
    )?;
    let main = ModuleLoader::load_project(main, PathBuf::new(), false, Some(sources))?;
    // Bound the size of an expanded sheet before allocating its rows.
    let width = main.spreadsheet.widest_row().max(1);
    let mut rows = 0usize;
    let mut has_open_fill = false;
    for row in &main.spreadsheet.rows {
        match row.fill.map_or(Some(1), |fill| fill.amount) {
            Some(amount) => rows = rows.saturating_add(amount),
            None => has_open_fill = true,
        }
    }
    if has_open_fill {
        rows = rows.max(crate::cell_options::ROW_MAX);
    }
    if rows.saturating_mul(width) > 100_000 {
        return Err(Error::InitError(
            "Browser sheets are limited to 100,000 cells".into(),
        ));
    }
    let output = if excel {
        Output::Excel("main.xlsx".into())
    } else {
        Output::Csv("main.csv".into())
    };
    let compiler = Compiler {
        input_filename,
        output,
        config: Config {
            use_cache: false,
            sheet_name: "Sheet1".into(),
            delimiter,
            ..Config::default()
        },
    };
    let module = compiler.eval(main)?;
    let mut bytes = Vec::new();
    if excel {
        let mut workbook = umya_spreadsheet::new_file_empty_worksheet();
        Excel::new(&compiler, "main.xlsx").populate(&module, &mut workbook)?;
        umya_spreadsheet::writer::xlsx::write_writer(&workbook, &mut bytes)
            .map_err(|e| compiler.output_error(format!("Cannot create workbook: {e}")))?;
    } else {
        Csv::new(&compiler, "main.csv").write_rows(
            &module,
            &ExistingValues::default(),
            csv::Writer::from_writer(&mut bytes),
        )?;
    }
    Ok(bytes)
}

// Reuse the CSV reader so embedded quotes and multiline fields display correctly.
#[wasm_bindgen]
pub fn preview(csv: &str) -> std::result::Result<String, String> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(csv.as_bytes());
    let mut rows = Vec::new();
    let mut count = 0usize;
    let mut width = 0;
    for record in reader.records() {
        let record = record.map_err(|e| e.to_string())?;
        count += 1;
        width = record.len();
        if count <= 100 {
            rows.push(
                record
                    .iter()
                    .take(30)
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
            );
        }
    }
    serde_json::to_string(&(count, width, rows)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_from_memory_and_write_csv() {
        let csv = render(
            "use tax\n---\nTea|=rate",
            r#"{"tax.csvpp":"rate := 7\n---"}"#,
            "|",
            false,
        )
        .unwrap();
        assert_eq!(csv, b"Tea,=7\n");
        assert!(render("use tax\n---\n=rate", "{}", ",", false).is_err());
    }

    #[test]
    fn workbook_in_memory() {
        let bytes = render("Tea,[[var=q]]2,=q*5", "{}", ",", true).unwrap();
        let book =
            umya_spreadsheet::reader::xlsx::read_reader(std::io::Cursor::new(bytes), true).unwrap();
        let sheet = book.sheet_by_name("Sheet1").unwrap();
        assert_eq!(sheet.cell("C1").unwrap().formula(), "(B1 * 5)");
    }
}
