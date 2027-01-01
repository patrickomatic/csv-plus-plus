use crate::target::{file_backer_upper, merge_rows, CompilationTarget, Csv, MergeResult};
use crate::{Module, Result};

impl CompilationTarget for Csv<'_> {
    fn write_backup(&self) -> Result<()> {
        file_backer_upper::backup_file(self.compiler, &self.path)?;
        Ok(())
    }

    fn write(&self, module: &Module) -> Result<()> {
        let existing_values = Self::read(&self.path, &self.compiler.output)?;

        let writer = csv::WriterBuilder::new()
            .flexible(true)
            .from_path(&self.path)
            .map_err(|e| {
                self.compiler
                    .output_error(format!("Unable to open output file for writing: {e:?}"))
            })?;

        self.write_rows(module, &existing_values, writer)
    }
}

impl Csv<'_> {
    pub(crate) fn write_rows<W: std::io::Write>(
        &self,
        module: &Module,
        existing_values: &crate::target::ExistingValues<String>,
        mut writer: csv::Writer<W>,
    ) -> Result<()> {
        let config = &self.compiler.config;
        let (x, y) = config.offsets()?;
        let existing = &existing_values.cells;
        let rows = &module.spreadsheet.rows;
        let preserve = !config.overwrite_values || config.offset != (0, 0);
        let mut width = x + module.spreadsheet.widest_row();
        let mut height = y + rows.len();
        if preserve {
            width = width.max(existing.iter().map(Vec::len).max().unwrap_or_default());
            height = height.max(existing.len());
        }
        for index in 0..height {
            let old = existing.get(index).map_or(&[][..], Vec::as_slice);
            let new = index.checked_sub(y).and_then(|i| rows.get(i));
            let cells = new.map_or(&[][..], |row| row.cells.as_slice());
            let output_row = merge_rows(old, cells, config, x, width).map(|cell| match cell {
                MergeResult::New(v) => v.to_string(),
                MergeResult::Existing(v) => v,
                MergeResult::Empty => String::new(),
            });
            writer.write_record(output_row).map_err(|e| {
                self.compiler
                    .output_error(format!("Unable to write row {index}: {e}"))
            })?;
        }

        writer.flush().map_err(|e| {
            self.compiler
                .output_error(format!("Unable to finish writing to output: {e}"))
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;
    use crate::*;

    #[test]
    fn write() {
        let test_file = &TestSourceCode::new(
            "csv",
            "foo,bar,baz
one,,two,,three
",
        );
        let output_file = test_file.output_file.clone();
        let compiler: Compiler = test_file.into();
        let module = compiler.compile().unwrap();
        let csv = Csv::new(&compiler, output_file);

        assert!(csv.write(&module).is_ok());
    }
}
