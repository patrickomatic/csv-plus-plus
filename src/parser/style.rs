//! Named styles are parsed once per module and applied in option order.
use super::cell_lexer::{CellLexer, Token, TokenMatch};
use crate::cell_options::{
    BorderSide, BorderStyle, HorizontalAlign, NumberFormat, TextFormat, TextWrap, VerticalAlign,
};
use crate::error::{BadInput, ParseResult};
use crate::{ArcSourceCode, Rgb};
use csvp::{Field, SourcePosition};
use std::collections::HashMap;

pub(crate) type Styles = HashMap<String, Vec<Formatting>>;

#[derive(Clone, Debug)]
pub(crate) enum Formatting {
    Border(BorderSide),
    BorderColor(Rgb),
    BorderStyle(BorderStyle),
    Color(Rgb),
    FontColor(Rgb),
    FontFamily(String),
    FontSize(u8),
    Horizontal(HorizontalAlign),
    Vertical(VerticalAlign),
    Number(NumberFormat),
    Text(TextFormat),
    Wrap(TextWrap),
}

impl Formatting {
    pub(super) fn parse(name: TokenMatch, lexer: &mut CellLexer<'_>) -> ParseResult<Self> {
        lexer.take_token(Token::Equals)?;
        Ok(match name.str_match.as_str() {
            "b" | "border" => Self::Border(lexer.take_token(Token::Identifier)?.try_into()?),
            "bc" | "bordercolor" => Self::BorderColor(lexer.take_token(Token::Color)?.try_into()?),
            "bs" | "borderstyle" => {
                Self::BorderStyle(lexer.take_token(Token::Identifier)?.try_into()?)
            }
            "c" | "color" => Self::Color(lexer.take_token(Token::Color)?.try_into()?),
            "fc" | "fontcolor" => Self::FontColor(lexer.take_token(Token::Color)?.try_into()?),
            "ff" | "fontfamily" => Self::FontFamily(lexer.take_token(Token::String)?.str_match),
            "fs" | "fontsize" => {
                let size = lexer.take_token(Token::PositiveNumber)?;
                Self::FontSize(
                    size.str_match.parse().map_err(|e| {
                        size.into_parse_error(format!("Error parsing fontsize: {e}"))
                    })?,
                )
            }
            "ha" | "halign" => Self::Horizontal(lexer.take_token(Token::Identifier)?.try_into()?),
            "va" | "valign" => Self::Vertical(lexer.take_token(Token::Identifier)?.try_into()?),
            "nf" | "numberformat" => Self::Number(lexer.take_token(Token::Identifier)?.try_into()?),
            "t" | "text" => Self::Text(lexer.take_token(Token::Identifier)?.try_into()?),
            "w" | "wrap" => Self::Wrap(lexer.take_token(Token::Identifier)?.try_into()?),
            _ => return Err(name.into_parse_error("Expected a formatting option")),
        })
    }
}

pub(super) fn parse_style(
    input: &str,
    start: SourcePosition,
    source: ArcSourceCode,
) -> ParseResult<Vec<Formatting>> {
    // CellLexer uses byte offsets into a field. Map them back to the definition.
    let field = Field {
        address: a1::Address::new(0, 0),
        value: input.to_owned(),
        positions: (0..input.len())
            .map(|i| (start.line_offset + i, start.line_number).into())
            .collect(),
    };
    let mut lexer = CellLexer::new(&field, source);
    lexer.take_token(Token::StartCellOptions)?;
    let mut options = Vec::new();
    loop {
        let name = lexer.take_token(Token::OptionName)?;
        options.push(Formatting::parse(name, &mut lexer)?);
        if lexer.maybe_take_end_options().is_some() {
            return Ok(options);
        }
        lexer.maybe_take_slash();
    }
}

#[cfg(test)]
mod tests {
    use crate::cell_options::{HorizontalAlign, TextFormat, VerticalAlign};
    use crate::{Module, ModulePath, Result, SourceCode};

    fn parse(input: &str) -> Result<Module> {
        Module::parse(
            ModulePath::new("main"),
            SourceCode::new(input, "main.csvpp"),
            ',',
        )
    }

    #[test]
    fn styles_share_inline_formatting_and_respect_option_order() {
        let module = parse(
            "price := 5
header := [[t=bold / halign=center / valign=center / fs=20]]
accent_2 := [[fc=#ff0000 ff='Café Sans' t=italic]] # comment
---
# skipped
![[#header]]One,[[#accent_2 fs=15]]Two
[[fs=8 #header #accent_2 var=foo]]3,=price",
        )
        .unwrap();
        let mut rows = module.spreadsheet.rows.iter();
        let mut first = rows.next().unwrap().cells.iter();
        let heading = first.next().unwrap();
        assert_eq!(heading.font_size, Some(20));
        assert_eq!(heading.horizontal_align, HorizontalAlign::Center);
        assert_eq!(heading.vertical_align, VerticalAlign::Center);
        assert!(heading.font_color.is_none());
        let second = first.next().unwrap();
        assert_eq!(second.font_size, Some(15));
        assert_eq!(second.font_family.as_deref(), Some("Café Sans"));
        assert!(second.font_color.is_some());
        assert!(second.text_formats.contains(&TextFormat::Bold));
        assert!(second.text_formats.contains(&TextFormat::Italic));
        let mut last = rows.next().unwrap().cells.iter();
        let value = last.next().unwrap();
        assert_eq!(value.font_size, Some(20));
        assert_eq!(value.var.as_deref(), Some("foo"));
        assert_eq!(value.parsed_value, "3");
        assert!(last.next().unwrap().font_size.is_none());
    }

    #[test]
    fn style_errors_include_unused_definitions() {
        for (source, expected) in [
            ("[[#missing]]text", "Unknown style #missing"),
            (
                "x := [[t=bold]]\nx := [[fs=12]]\n---\na",
                "Duplicate style #x",
            ),
            ("x := [[var=foo]]\n---\na", "Expected a formatting option"),
            ("x := [[fs=999]]\n---\na", "Error parsing fontsize"),
        ] {
            let err = parse(source).unwrap_err().to_string();
            assert!(err.contains(expected), "{err}");
        }
    }
}
