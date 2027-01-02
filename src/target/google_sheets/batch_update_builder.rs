use super::google_sheets_cell;
use crate::ast::Node;
use crate::{Cell, Compiler, Error, Module, Result};
use google_sheets4::api;
use std::str::FromStr;

pub(super) struct BatchUpdateBuilder<'a> {
    sheet: &'a api::Sheet,
    compiler: &'a Compiler,
    module: &'a Module,
}

impl<'a> BatchUpdateBuilder<'a> {
    pub(super) fn new(compiler: &'a Compiler, module: &'a Module, sheet: &'a api::Sheet) -> Self {
        Self {
            sheet,
            compiler,
            module,
        }
    }

    pub(super) fn build(&self) -> Result<api::BatchUpdateSpreadsheetRequest> {
        let (x, y) = self.compiler.config.offsets()?;
        let mut requests = Vec::new();
        let mut batch = Vec::new();
        let mut locks = super::protection::Locks::new(self.sheet);
        for (index, row) in self.module.spreadsheet.rows.iter().enumerate() {
            let r = y + index;
            let existing = self
                .sheet
                .data
                .as_ref()
                .and_then(|data| data.first())
                .and_then(|grid| grid.row_data.as_ref())
                .and_then(|rows| rows.get(r))
                .and_then(|data| data.values.as_deref())
                .unwrap_or_default();
            // Never send existing cells back through a wildcard update in safe mode.
            let occupied = |i: usize| {
                !self.compiler.config.overwrite_values
                    && existing.get(x + i).is_some_and(|cell| {
                        cell.user_entered_value.is_some() || cell.effective_value.is_some()
                    })
            };
            locks.row(self.sheet, x, r, &row.cells, occupied)?;
            if (0..row.cells.len()).any(occupied) {
                if !batch.is_empty() {
                    requests.push(self.request(x, r - batch.len(), std::mem::take(&mut batch))?);
                }
                let mut run = Vec::new();
                for (i, cell) in row.cells.iter().enumerate() {
                    if !occupied(i) {
                        run.push(Self::cell_data(cell));
                    } else if !run.is_empty() {
                        requests.push(self.request(
                            x + i - run.len(),
                            r,
                            vec![api::RowData {
                                values: Some(std::mem::take(&mut run)),
                            }],
                        )?);
                    }
                }
                if !run.is_empty() {
                    requests.push(self.request(
                        x + row.cells.len() - run.len(),
                        r,
                        vec![api::RowData { values: Some(run) }],
                    )?);
                }
            } else {
                batch.push(api::RowData {
                    values: Some(row.cells.iter().map(Self::cell_data).collect()),
                });
                if batch.len() == 1000 {
                    requests.push(self.request(
                        x,
                        r + 1 - batch.len(),
                        std::mem::take(&mut batch),
                    )?);
                }
            }
        }
        if !batch.is_empty() {
            requests.push(self.request(
                x,
                y + self.module.spreadsheet.rows.len() - batch.len(),
                batch,
            )?);
        }
        requests.extend(locks.requests);
        Ok(api::BatchUpdateSpreadsheetRequest {
            requests: Some(requests),
            ..Default::default()
        })
    }

    fn request(&self, x: usize, y: usize, rows: Vec<api::RowData>) -> Result<api::Request> {
        let sheet_id = self
            .sheet
            .properties
            .as_ref()
            .and_then(|p| p.sheet_id)
            .ok_or_else(|| Error::GoogleSetupError("Missing worksheet ID".into()))?;
        let index = |n| {
            i32::try_from(n)
                .map_err(|_| self.compiler.output_error("Google Sheets offset too large"))
        };
        let fields = google_sheets4::FieldMask::from_str("*").map_err(|e| {
            self.compiler
                .output_error(format!("Invalid field mask: {e}"))
        })?;
        Ok(api::Request {
            update_cells: Some(api::UpdateCellsRequest {
                fields: Some(fields),
                start: Some(api::GridCoordinate {
                    column_index: Some(index(x)?),
                    row_index: Some(index(y)?),
                    sheet_id: Some(sheet_id),
                }),
                rows: Some(rows),
                range: None,
            }),
            ..Default::default()
        })
    }

    fn cell_data(cell: &Cell) -> api::CellData {
        let gs_cell = google_sheets_cell::GoogleSheetsCell(cell);
        api::CellData {
            data_validation: gs_cell.data_validation_rule(),
            user_entered_format: Some(gs_cell.cell_format()),
            user_entered_value: Self::user_entered_value(cell),
            note: cell.note.clone(),
            ..Default::default()
        }
    }

    // TODO: make sure `Node::DateTime`s work as expected.  this says we need to convert them to a
    // double:
    // https://developers.google.com/sheets/api/reference/rest/v4/spreadsheets/other#ExtendedValue
    fn user_entered_value(cell: &Cell) -> Option<api::ExtendedValue> {
        if let Some(ast) = &cell.ast {
            Some(match ast.clone().into_inner() {
                Node::Boolean(b) => api::ExtendedValue {
                    bool_value: Some(b),
                    ..Default::default()
                },
                Node::Text(t) => api::ExtendedValue {
                    string_value: Some(t),
                    ..Default::default()
                },
                Node::Float {
                    value,
                    percentage,
                    sign: None,
                } if !percentage => api::ExtendedValue {
                    number_value: Some(value),
                    ..Default::default()
                },
                Node::Integer {
                    value,
                    percentage,
                    sign: None,
                } if !percentage => api::ExtendedValue {
                    #[allow(clippy::cast_precision_loss)]
                    number_value: Some(value as f64),
                    ..Default::default()
                },
                _ => api::ExtendedValue {
                    formula_value: Some(format!("={ast}")),
                    ..Default::default()
                },
            })
        } else if cell.parsed_value.is_empty() {
            None
        } else {
            Some(api::ExtendedValue {
                string_value: Some(cell.parsed_value.clone()),
                ..Default::default()
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;
    use crate::*;

    #[test]
    fn safe_mode_skips_occupied_cells_at_the_destination() {
        let mut compiler = build_compiler();
        compiler.config.offset = (2, 1);
        compiler.config.overwrite_values = false;
        let mut module = build_module();
        module.spreadsheet.rows = vec![
            Row {
                cells: vec![Cell::new(build_field("new", (0, 0))); 3],
                ..Default::default()
            };
            3
        ];
        let mut values = vec![api::CellData::default(); 3];
        values.push(api::CellData {
            user_entered_value: Some(api::ExtendedValue {
                number_value: Some(0.0),
                ..Default::default()
            }),
            ..Default::default()
        });
        let sheet = api::Sheet {
            properties: Some(api::SheetProperties {
                sheet_id: Some(19),
                ..Default::default()
            }),
            data: Some(vec![api::GridData {
                row_data: Some(vec![
                    api::RowData::default(),
                    api::RowData::default(),
                    api::RowData {
                        values: Some(values),
                    },
                ]),
                ..Default::default()
            }]),
            ..Default::default()
        };
        let requests = BatchUpdateBuilder::new(&compiler, &module, &sheet)
            .build()
            .unwrap()
            .requests
            .unwrap();
        let writes = requests
            .into_iter()
            .map(|req| {
                let update = req.update_cells.unwrap();
                let start = update.start.unwrap();
                let rows = update.rows.unwrap();
                assert_eq!(rows.len(), 1);
                (
                    start.column_index.unwrap(),
                    start.row_index.unwrap(),
                    rows.first().unwrap().values.as_ref().unwrap().len(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(writes, [(2, 1, 3), (2, 2, 1), (4, 2, 1), (2, 3, 3)]);
    }

    #[test]
    fn lock_runs_follow_offsets_and_preserve_other_protections() {
        let mut compiler = build_compiler();
        compiler.config.offset = (2, 1);
        let mut module = build_module();
        let mut cell = Cell::new(build_field("text", (0, 0)));
        cell.lock = true;
        module.spreadsheet.rows = vec![Row {
            cells: vec![cell; 3],
            ..Default::default()
        }];
        let mut sheet = api::Sheet {
            properties: Some(api::SheetProperties {
                sheet_id: Some(19),
                ..Default::default()
            }),
            ..Default::default()
        };
        let build = |module: &Module, sheet: &api::Sheet| {
            BatchUpdateBuilder::new(&compiler, module, sheet)
                .build()
                .unwrap()
                .requests
                .unwrap()
        };
        let mut requests = build(&module, &sheet);
        assert_eq!(requests.len(), 2);
        let mut lock = requests
            .pop()
            .unwrap()
            .add_protected_range
            .unwrap()
            .protected_range
            .unwrap();
        let grid = lock.range.as_ref().unwrap();
        assert_eq!(grid.sheet_id, Some(19));
        assert_eq!(
            (grid.start_row_index, grid.end_row_index),
            (Some(1), Some(2))
        );
        assert_eq!(
            (grid.start_column_index, grid.end_column_index),
            (Some(2), Some(5))
        );
        assert_eq!(lock.warning_only, Some(false));
        assert_eq!(
            lock.editors.as_ref().unwrap().domain_users_can_edit,
            Some(false)
        );
        lock.protected_range_id = Some(42);
        let mut unrelated = lock.clone();
        unrelated.description = Some("manual".into());
        unrelated.protected_range_id = Some(43);
        sheet.protected_ranges = Some(vec![lock, unrelated]);
        assert_eq!(build(&module, &sheet).len(), 1);
        module
            .spreadsheet
            .rows
            .first_mut()
            .unwrap()
            .cells
            .get_mut(1)
            .unwrap()
            .lock = false;
        let requests = build(&module, &sheet);
        let removed: Vec<_> = requests
            .iter()
            .filter_map(|req| req.delete_protected_range.as_ref()?.protected_range_id)
            .collect();
        assert_eq!(removed, [42]);
        let spans: Vec<_> = requests
            .iter()
            .filter_map(|req| {
                let range = req
                    .add_protected_range
                    .as_ref()?
                    .protected_range
                    .as_ref()?
                    .range
                    .as_ref()?;
                Some((range.start_column_index?, range.end_column_index?))
            })
            .collect();
        assert_eq!(spans, [(2, 3), (4, 5)]);
    }

    #[test]
    fn build() {
        let mut compiler = build_compiler();
        compiler.config.offset = (4, 7);

        let mut spreadsheet = Spreadsheet::default();
        spreadsheet.rows.push(Row {
            cells: vec![Cell::new(build_field("Test", (0, 0)))],
            ..Default::default()
        });

        spreadsheet.rows = spreadsheet.rows.into_iter().cycle().take(2001).collect();
        let module = Module {
            module_path: ModulePath::new("foo"),
            scope: Scope::default(),
            spreadsheet,
            ..build_module()
        };
        let sheet = api::Sheet {
            properties: Some(api::SheetProperties {
                sheet_id: Some(82),
                ..Default::default()
            }),
            ..Default::default()
        };
        let requests = BatchUpdateBuilder::new(&compiler, &module, &sheet)
            .build()
            .unwrap()
            .requests
            .unwrap();
        assert_eq!(requests.len(), 3);
        for (request, (row, count)) in
            requests
                .into_iter()
                .zip([(7, 1000), (1007, 1000), (2007, 1)])
        {
            let update = request.update_cells.unwrap();
            let start = update.start.unwrap();
            assert_eq!(start.sheet_id, Some(82));
            assert_eq!(start.column_index, Some(4));
            assert_eq!(start.row_index, Some(row));
            assert_eq!(update.rows.unwrap().len(), count);
        }
    }
}
