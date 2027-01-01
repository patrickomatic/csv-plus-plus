#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

mod common;
use common::assert_fixture_compiles_ok;

#[test]
fn all_features_csv() {
    assert_fixture_compiles_ok("all_features", "csv");
}

#[test]
fn all_features_shorthand_csv_no_code_section() {
    assert_fixture_compiles_ok("all_features_shorthand", "csv");
}

fn get_cell<'a>(
    spreadsheet: &'a umya_spreadsheet::Workbook,
    cell: &str,
) -> &'a umya_spreadsheet::Cell {
    spreadsheet
        .sheet_by_name("all_features")
        .unwrap()
        .cell(cell)
        .unwrap()
}

#[test]
fn all_features_excel() {
    let setup = assert_fixture_compiles_ok("all_features", "xlsx");

    let s = umya_spreadsheet::reader::xlsx::read(&setup.output_path).unwrap();
    // borders
    dbg!(get_cell(&s, "B2").style());
    assert_eq!(
        get_cell(&s, "B2")
            .style()
            .borders()
            .unwrap()
            .top()
            .border_style(),
        umya_spreadsheet::structs::Border::BORDER_THIN
    );

    // color
    assert_eq!(
        get_cell(&s, "B13")
            .style()
            .fill()
            .unwrap()
            .pattern_fill()
            .unwrap()
            .foreground_color()
            .unwrap()
            .argb_str(),
        "FFFF0000"
    );
    assert_eq!(
        get_cell(&s, "B22")
            .style()
            .font()
            .unwrap()
            .color()
            .argb_str(),
        "FFFF0000"
    );

    // text formats
    assert!(get_cell(&s, "B52").style().font().unwrap().bold());
    assert!(get_cell(&s, "B53").style().font().unwrap().italic());
    assert_eq!(
        get_cell(&s, "B54").style().font().unwrap().underline(),
        "single"
    );
    assert!(get_cell(&s, "B55").style().font().unwrap().strikethrough());

    // fonts
    assert_eq!(get_cell(&s, "B30").style().font().unwrap().size(), 20.0);

    // alignments
    assert_eq!(
        get_cell(&s, "B34")
            .style()
            .alignment()
            .unwrap()
            .horizontal(),
        &umya_spreadsheet::HorizontalAlignmentValues::Left
    );
    assert_eq!(
        get_cell(&s, "B84").style().alignment().unwrap().vertical(),
        &umya_spreadsheet::VerticalAlignmentValues::Top
    );
}

// TODO:
// #[test]
// fn all_features_google_sheets() {
// }
