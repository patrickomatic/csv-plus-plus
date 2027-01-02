//! Manage only bounded, single-row ranges created by csv++.
use crate::{Cell, Error, Result};
use google_sheets4::api;
use std::collections::HashMap;
use std::ops::Range;

const LABEL: &str = "csv++:lock:v1";

#[derive(Default)]
pub(super) struct Locks<'a> {
    existing: HashMap<usize, Vec<(&'a api::ProtectedRange, Range<usize>)>>,
    pub(super) requests: Vec<api::Request>,
}

impl<'a> Locks<'a> {
    pub(super) fn new(sheet: &'a api::Sheet) -> Self {
        let mut locks = Self::default();
        for old in sheet.protected_ranges.iter().flatten() {
            if old.description.as_deref() != Some(LABEL)
                || old.named_range_id.is_some()
                || old.table_id.is_some()
                || old.protected_range_id.is_none()
                || old.warning_only == Some(true)
            {
                continue;
            }
            let Some(grid) = &old.range else { continue };
            let (Some(row), Some(end_row), Some(start), Some(end)) = (
                grid.start_row_index,
                grid.end_row_index,
                grid.start_column_index,
                grid.end_column_index,
            ) else {
                continue;
            };
            if grid.sheet_id != sheet.properties.as_ref().and_then(|p| p.sheet_id) {
                continue;
            }
            if row.checked_add(1) != Some(end_row) || start >= end {
                continue;
            }
            if let (Ok(r), Ok(x), Ok(stop)) = (
                usize::try_from(row),
                usize::try_from(start),
                usize::try_from(end),
            ) {
                locks.existing.entry(r).or_default().push((old, x..stop));
            }
        }
        locks
    }

    pub(super) fn row(
        &mut self,
        sheet: &api::Sheet,
        x: usize,
        y: usize,
        cells: &[Cell],
        skip: impl Fn(usize) -> bool,
    ) -> Result<()> {
        let existing = self.existing.remove(&y).unwrap_or_default();
        if existing.is_empty() && !cells.iter().any(|c| c.lock) {
            return Ok(());
        }
        let id = sheet
            .properties
            .as_ref()
            .and_then(|p| p.sheet_id)
            .ok_or_else(|| Error::GoogleSetupError("Missing worksheet ID".into()))?;
        let mut wanted: Vec<_> = cells
            .iter()
            .enumerate()
            .map(|(i, c)| c.lock && !skip(i))
            .collect();
        for (old, span) in existing {
            // A partial overwrite can split an old range. Preserve its editors
            // and all cells outside the update, including safe-mode gaps.
            let mut start = span.start;
            for col in span.start.max(x)..span.end.min(x + cells.len()) {
                let i = col - x;
                if let Some(lock) = wanted.get_mut(i) {
                    if cells.get(i).is_some_and(|cell| cell.lock) || skip(i) {
                        *lock = false;
                    } else {
                        if start < col {
                            self.add(id, y, start..col, old.editors.clone())?;
                        }
                        start = col + 1;
                    }
                }
            }
            if start != span.start {
                self.requests.push(api::Request {
                    delete_protected_range: Some(api::DeleteProtectedRangeRequest {
                        protected_range_id: old.protected_range_id,
                    }),
                    ..Default::default()
                });
                if start < span.end {
                    self.add(id, y, start..span.end, old.editors.clone())?;
                }
            }
        }
        let mut start = None;
        for (i, locked) in wanted.into_iter().chain([false]).enumerate() {
            if locked {
                start.get_or_insert(x + i);
            } else if let Some(first) = start.take() {
                self.add(
                    id,
                    y,
                    first..x + i,
                    Some(api::Editors {
                        users: Some(Vec::new()),
                        groups: Some(Vec::new()),
                        domain_users_can_edit: Some(false),
                    }),
                )?;
            }
        }
        Ok(())
    }

    fn add(
        &mut self,
        id: i32,
        row: usize,
        span: Range<usize>,
        editors: Option<api::Editors>,
    ) -> Result<()> {
        let index = |i| {
            i32::try_from(i).map_err(|_| {
                Error::GoogleSetupError("Lock range exceeds Google Sheets limits".into())
            })
        };
        let range = api::GridRange {
            sheet_id: Some(id),
            start_row_index: Some(index(row)?),
            end_row_index: Some(index(row + 1)?),
            start_column_index: Some(index(span.start)?),
            end_column_index: Some(index(span.end)?),
        };
        self.requests.push(api::Request {
            add_protected_range: Some(api::AddProtectedRangeRequest {
                protected_range: Some(api::ProtectedRange {
                    range: Some(range),
                    description: Some(LABEL.into()),
                    warning_only: Some(false),
                    editors,
                    ..Default::default()
                }),
            }),
            ..Default::default()
        });
        Ok(())
    }
}
