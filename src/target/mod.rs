use crate::{Cell, Config, Module, Result};

mod csv;
mod excel;
mod file_backer_upper;
#[cfg(feature = "google-sheets")]
mod google_sheets;
mod open_document;

pub(crate) use crate::target::csv::Csv;
pub(crate) use excel::Excel;
#[cfg(feature = "google-sheets")]
pub(crate) use google_sheets::GoogleSheets;
pub(crate) use open_document::OpenDocument;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ExistingCell<V: Clone> {
    Value(V),
    Empty,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ExistingValues<V: Clone> {
    cells: Vec<Vec<ExistingCell<V>>>,
}

#[allow(clippy::module_name_repetitions)]
pub trait CompilationTarget {
    /// Create a backup of the spreadsheet, at the given target (for most this is making a copy of
    /// a file, but different for Google Sheets
    ///
    /// # Errors
    ///
    /// * OS-level I/O errors
    fn write_backup(&self) -> Result<()>;

    /// Write the compiled `Module` to the target.
    ///
    /// # Errors
    ///
    /// * OS-level I/O errors
    fn write(&self, module: &Module) -> Result<()>;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MergeResult<V: Clone> {
    Existing(V),
    New(Box<Cell>),
    Empty,
}

fn merge_rows<'a, V: Clone>(
    existing_row: &'a [ExistingCell<V>],
    module_row: &'a [Cell],
    config: &'a Config,
    x: usize,
    width: usize,
) -> impl ExactSizeIterator<Item = MergeResult<V>> + 'a {
    (0..width).map(move |i| {
        merge_cell(
            existing_row.get(i).unwrap_or(&ExistingCell::Empty),
            i.checked_sub(x).and_then(|col| module_row.get(col)),
            config,
        )
    })
}

fn merge_cell<V: Clone>(
    existing: &ExistingCell<V>,
    new: Option<&Cell>,
    config: &Config,
) -> MergeResult<V> {
    if let Some(new_val) = new {
        match existing {
            ExistingCell::Value(v) => {
                // both new and existing values
                if config.overwrite_values {
                    MergeResult::New(Box::new(new_val.clone()))
                } else {
                    MergeResult::Existing(v.clone())
                }
            }
            ExistingCell::Empty => MergeResult::New(Box::new(new_val.clone())),
        }
    } else {
        // no new value - return existing or empty
        match existing {
            ExistingCell::Value(v) => MergeResult::Existing(v.clone()),
            ExistingCell::Empty => MergeResult::Empty,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    fn build_config(overwrite_values: bool) -> Config {
        Config {
            overwrite_values,
            ..Default::default()
        }
    }

    #[test]
    fn merge_rows_different_lengths() {
        let config = build_config(false);
        let existing = vec![
            ExistingCell::Value(1),
            ExistingCell::Value(2),
            ExistingCell::Value(3),
        ];
        let new = vec![Cell::new(build_field("new value", (0, 0)))];
        let merged_row = merge_rows(&existing, &new, &config, 0, existing.len());

        assert_eq!(
            merged_row.collect::<Vec<_>>(),
            vec![
                MergeResult::Existing(1),
                MergeResult::Existing(2),
                MergeResult::Existing(3)
            ]
        );
    }

    #[test]
    fn merge_rows_overwrite_false() {
        let config = build_config(false);

        assert_eq!(
            MergeResult::Empty,
            merge_cell(&ExistingCell::<usize>::Empty, None, &config)
        );

        assert_eq!(
            MergeResult::Existing(1),
            merge_cell(&ExistingCell::Value(1), None, &config)
        );

        let cell = Cell::new(build_field("new value", (0, 0)));
        assert_eq!(
            MergeResult::Existing(1),
            merge_cell(&ExistingCell::Value(1), Some(&cell), &config)
        );
    }

    #[test]
    fn merge_cell_overwrite_true() {
        let config = build_config(true);

        assert_eq!(
            MergeResult::Empty,
            merge_cell(&ExistingCell::<usize>::Empty, None, &config)
        );

        assert_eq!(
            MergeResult::Existing(1),
            merge_cell(&ExistingCell::Value(1), None, &config)
        );

        let cell = Cell::new(build_field("new value", (0, 0)));
        assert_eq!(
            MergeResult::New(Box::new(cell.clone())),
            merge_cell(&ExistingCell::Value(1), Some(&cell), &config)
        );
    }
}
