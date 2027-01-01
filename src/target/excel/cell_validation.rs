use crate::cell_options::DataValidation;
use umya_spreadsheet as u;

#[derive(Debug)]
pub(super) struct CellValidation(pub(super) a1::Address, pub(super) DataValidation);

// Excel permits several disjoint ranges per rule. When updating one cell,
// keep the rest of its rectangle covered without enumerating every cell.
pub(super) fn exclude_cell(rule: &mut u::DataValidation, position: a1::Address) {
    use u::helper::coordinate::coordinate_from_index;
    let x = position.column.x + 1;
    let y = position.row.y + 1;
    let ranges = rule.sequence_of_references_mut().range_collection_mut();
    let mut pieces = Vec::new();
    ranges.retain(|range| {
        let left = range
            .coordinate_start_col()
            .map_or(1, u::ColumnReference::num);
        let top = range.coordinate_start_row().map_or(1, u::RowReference::num);
        let right = range.coordinate_end_col().map_or_else(
            || {
                if range.coordinate_start_col().is_some() {
                    left
                } else {
                    16_384
                }
            },
            u::ColumnReference::num,
        );
        let bottom = range.coordinate_end_row().map_or_else(
            || {
                if range.coordinate_start_row().is_some() {
                    top
                } else {
                    1_048_576
                }
            },
            u::RowReference::num,
        );
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return true;
        };
        if !(left..=right).contains(&x) || !(top..=bottom).contains(&y) {
            return true;
        }
        let mut add = |l, t, r, b| {
            let mut piece = u::structs::Range::default();
            let start = coordinate_from_index(l, t);
            if l == r && t == b {
                piece.set_range(start);
            } else {
                piece.set_range(format!("{start}:{}", coordinate_from_index(r, b)));
            }
            pieces.push(piece);
        };
        if top < y {
            add(left, top, right, y - 1);
        }
        if bottom > y {
            add(left, y + 1, right, bottom);
        }
        if left < x {
            add(left, y, x - 1, y);
        }
        if right > x {
            add(x + 1, y, right, y);
        }
        false
    });
    ranges.extend(pieces);
}

macro_rules! custom_validation {
    ($v:ident, $type:ident, $formula1:expr, $prompt:expr) => {
        $v.set_formula1($formula1.to_string())
            .set_show_input_message(true)
            .set_show_error_message(true)
            .set_type(u::DataValidationValues::$type)
            .set_prompt($prompt)
    };
    ($v:ident, $type:ident, $formula1:expr, $formula2:expr, $prompt:expr) => {
        custom_validation!($v, $type, $formula1, $prompt).set_formula2($formula2.to_string())
    };
}

macro_rules! validation {
    ($v:ident, $type:ident, $op:ident, $formula1:expr, $prompt:expr) => {
        custom_validation!($v, $type, $formula1, $prompt)
            .set_operator(u::DataValidationOperatorValues::$op)
    };
    ($v:ident, $type:ident, $op:ident, $formula1:expr, $formula2:expr, $prompt:expr) => {
        custom_validation!($v, $type, $formula1, $formula2, $prompt)
            .set_operator(u::DataValidationOperatorValues::$op)
    };
}

macro_rules! date_validation {
    ($v:ident, $op:ident, $formula1:ident, $prompt:expr) => {
        validation!($v, Date, $op, $formula1.distance_from_epoch(), $prompt)
    };
    ($v:ident, $op:ident, $formula1:ident, $formula2:ident, $prompt:expr) => {
        validation!(
            $v,
            Date,
            $op,
            $formula1.distance_from_epoch(),
            $formula2.distance_from_epoch(),
            $prompt
        )
    };
}

// TODO:
// * optimize this so there isn't a separate data validation for each cell - if a data validation
//     is placed on a fill, we can specify the range covered by that fill instead of each cell
// * .set_allow_blank()? does GS allow that? I think we'd need additional syntax for required vs
//     not required validations
// * .set_prompt_title() too?
// * does it matter that I use Decimal rather than Whole?
impl From<CellValidation> for u::DataValidation {
    #[allow(clippy::too_many_lines)]
    fn from(CellValidation(position, dv): CellValidation) -> Self {
        let mut sqref = u::SequenceOfReferences::default();
        sqref.set_sqref(position.to_string());

        let mut v = u::DataValidation::default();
        v.set_sequence_of_references(sqref);

        match dv {
            DataValidation::Custom(c) => {
                custom_validation!(v, Custom, c, format!("Custom formula: {c}"))
            }

            DataValidation::DateAfter(d) => {
                date_validation!(v, GreaterThan, d, format!("Date after {d}"))
            }

            DataValidation::DateBefore(d) => {
                date_validation!(v, LessThan, d, format!("Date before {d}"))
            }

            DataValidation::DateBetween(d1, d2) => {
                date_validation!(v, Between, d1, d2, format!("Date between {d1} and {d2}"))
            }

            DataValidation::DateEqualTo(d) => {
                date_validation!(v, Equal, d, format!("Date equal to {d}"))
            }

            DataValidation::DateIsValid => {
                let f = format!("=ISNUMBER(DAY({position}))");
                custom_validation!(v, Custom, f, "Date is valid")
            }

            DataValidation::DateNotBetween(d1, d2) => {
                date_validation!(
                    v,
                    NotBetween,
                    d1,
                    d2,
                    format!("Date not between {d1} and {d2}")
                )
            }

            DataValidation::DateOnOrAfter(d) => {
                date_validation!(v, GreaterThanOrEqual, d, format!("Date on or after {d}"))
            }

            DataValidation::DateOnOrBefore(d) => {
                date_validation!(v, LessThanOrEqual, d, format!("Date on or before {d}"))
            }

            DataValidation::NumberBetween(n1, n2) => {
                validation!(
                    v,
                    Decimal,
                    Between,
                    n1,
                    n2,
                    format!("Number between {n1} and {n2}")
                )
            }

            DataValidation::NumberEqualTo(n) => {
                validation!(v, Decimal, Equal, n, format!("Number equal to {n}"))
            }

            DataValidation::NumberGreaterThan(n) => {
                validation!(
                    v,
                    Decimal,
                    GreaterThan,
                    n,
                    format!("Number greater than {n}")
                )
            }

            DataValidation::NumberGreaterThanOrEqualTo(n) => {
                validation!(
                    v,
                    Decimal,
                    GreaterThanOrEqual,
                    n,
                    format!("Number greater than or equal to {n}")
                )
            }

            DataValidation::NumberLessThan(n) => {
                validation!(v, Decimal, LessThan, n, format!("Number less than {n}"))
            }

            DataValidation::NumberLessThanOrEqualTo(n) => {
                validation!(
                    v,
                    Decimal,
                    LessThanOrEqual,
                    n,
                    format!("Number less than or equal to {n}")
                )
            }

            DataValidation::NumberNotBetween(n1, n2) => {
                validation!(
                    v,
                    Decimal,
                    NotBetween,
                    n1,
                    n2,
                    format!("Number not between {n1} and {n2}")
                )
            }

            DataValidation::NumberNotEqualTo(n) => {
                validation!(v, Decimal, NotEqual, n, format!("Number not equal to {n}"))
            }

            DataValidation::TextContains(t) => {
                let f = format!("=ISNUMBER(SEARCH(\"{t}\", {position}))");
                custom_validation!(v, Custom, f, format!("Text contains \"{t}\""))
            }

            DataValidation::TextDoesNotContain(t) => {
                let f = format!("=NOT(ISNUMBER(SEARCH(\"{t}\", {position})))");
                custom_validation!(v, Custom, f, format!("Text does not contain \"{t}\""))
            }

            DataValidation::TextEqualTo(t) => {
                let f = format!("{position} = \"{t}\"");
                custom_validation!(v, Custom, f, format!("Text equal to \"{t}\""))
            }

            DataValidation::TextIsValidEmail => {
                // TODO: can probably do better, make a stdlib of useful functions?
                let f = format!("=ISNUMBER(MATCH(\"*@*.?*\", {position}, 0))");
                custom_validation!(v, Custom, f, "Text is valid email")
            }

            DataValidation::TextIsValidUrl => {
                // TODO
                let f = format!("=RegExpMatch({position}, \"^http\")");
                custom_validation!(v, Custom, f, "Text is valid URL")
            }

            DataValidation::ValueInList(values) => {
                let list_as_string = format!(
                    "\"{}\"",
                    values
                        .into_iter()
                        .map(|v| v.to_string().replace('"', ""))
                        .collect::<Vec<String>>()
                        .join(", ")
                );

                validation!(
                    v,
                    List,
                    Equal,
                    list_as_string,
                    format!("Value in list: {list_as_string}")
                )
            }

            DataValidation::ValueInRange(a1) => {
                validation!(v, List, Equal, a1, format!("Value in range {a1}"))
            }
        };

        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::*;

    #[test]
    fn replace_one_cell_of_a_shared_rule() {
        let mut rule = u::DataValidation::default();
        rule.sequence_of_references_mut().set_sqref("A1:C3 E5");
        exclude_cell(&mut rule, a1::Address::new(1, 1));
        assert_eq!(
            rule.sequence_of_references().get_sqref(),
            "E5 A1:C1 A3:C3 A2 C2"
        );
    }

    #[test]
    fn custom() {
        let cv: CellValidation = CellValidation(
            a1::Address::new(0, 0),
            DataValidation::Custom("foo".to_string()),
        );
        let dv: u::DataValidation = cv.into();

        assert!(dv.show_input_message());
        assert_eq!(dv.prompt(), "Custom formula: foo");
        assert_eq!(dv.formula1(), "foo");
    }

    // TODO: cover more scenarios

    #[test]
    fn value_in_list() {
        let cv: CellValidation = CellValidation(
            a1::Address::new(0, 0),
            DataValidation::ValueInList(vec![
                Node::reference("foo").into(),
                Node::reference("foo bar").into(),
            ]),
        );
        let dv: u::DataValidation = cv.into();

        assert!(dv.show_input_message());
        assert_eq!(dv.prompt(), "Value in list: \"foo, foo bar\"");
        assert_eq!(dv.formula1(), "\"foo, foo bar\"");
    }
}
