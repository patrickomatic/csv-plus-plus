//! Excel locks cells by default once sheet protection is enabled.
use std::collections::HashSet;
use umya_spreadsheet as u;

const COLUMNS: u32 = 16_384;

pub(super) enum Protection {
    Off,
    Selective,
    Existing,
}

impl Protection {
    pub(super) fn read(sheet: &u::Worksheet) -> Self {
        let Some(settings) = sheet.sheet_protection().filter(|p| p.sheet()) else {
            return Self::Off;
        };
        // Recognize our unlocked sheet defaults on subsequent writes. Leave
        // password-protected sheets and ordinary templates under their own rules.
        if settings.password_raw().is_empty()
            && settings.hash_value().is_empty()
            && sheet.column_dimensions().len() == COLUMNS as usize
            && sheet
                .column_dimensions()
                .iter()
                .all(|col| col.style().protection().is_some_and(|p| !p.locked()))
        {
            Self::Selective
        } else {
            Self::Existing
        }
    }

    pub(super) fn enable(&mut self, sheet: &mut u::Worksheet) {
        if !matches!(self, Self::Off) {
            return;
        }
        // The writer collapses adjacent columns with the same style into a
        // single range. This keeps even unused cells editable without creating rows.
        let columns = sheet.column_dimensions_mut();
        let existing: HashSet<_> = columns.iter().map(u::Column::col_num).collect();
        for index in 1..=COLUMNS {
            if !existing.contains(&index) {
                let mut column = u::Column::default();
                column.set_col_num(index);
                columns.push(column);
            }
        }
        for column in columns {
            column.style_mut().protection_mut().set_locked(false);
        }
        for row in sheet.row_dimensions_mut() {
            row.style_mut().protection_mut().set_locked(false);
        }
        for cell in sheet.cells_mut() {
            cell.style_mut().protection_mut().set_locked(false);
        }
        sheet.sheet_protection_mut().set_sheet(true);
        *self = Self::Selective;
    }

    pub(super) fn apply(&self, cell: &u::Cell, style: &mut u::Style, lock: bool) {
        if let Some(previous) = cell.style().protection() {
            style.set_protection(previous.clone());
        }
        if lock || matches!(self, Self::Selective) {
            style.protection_mut().set_locked(lock);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_existing_protection_on_template_cells() {
        let mut sheet = u::Worksheet::default();
        sheet.sheet_protection_mut().set_sheet(true);
        sheet
            .cell_mut("A1")
            .style_mut()
            .protection_mut()
            .set_locked(false);
        let column_count = sheet.column_dimensions().len();
        let mut mode = Protection::read(&sheet);
        mode.enable(&mut sheet);
        let mut style = u::Style::default();
        mode.apply(sheet.cell_mut("A1"), &mut style, false);
        assert!(!style.protection().unwrap().locked());
        assert_eq!(sheet.column_dimensions().len(), column_count);
        mode.apply(sheet.cell_mut("A1"), &mut style, true);
        assert!(style.protection().unwrap().locked());
    }
}
