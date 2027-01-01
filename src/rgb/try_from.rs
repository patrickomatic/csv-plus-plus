use super::Rgb;
use crate::error::{BadInput, ParseError, ParseResult};
use crate::parser::cell_lexer::TokenMatch;

impl TryFrom<TokenMatch> for Rgb {
    type Error = ParseError;

    fn try_from(input: TokenMatch) -> ParseResult<Self> {
        let hex = input
            .str_match
            .strip_prefix('#')
            .unwrap_or(&input.str_match);
        if !matches!(hex.len(), 3 | 4 | 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(input.into_parse_error(
                "Expected RGB, RGBA, RRGGBB or RRGGBBAA hex digits, optionally prefixed with '#'",
            ));
        }
        let mut rgba = String::with_capacity(8);
        for digit in hex.chars() {
            rgba.push(digit);
            if hex.len() <= 4 {
                rgba.push(digit);
            }
        }
        if rgba.len() == 6 {
            rgba.push_str("FF");
        }
        let [r, g, b, a] = u32::from_str_radix(&rgba, 16)
            .map_err(|e| input.into_parse_error(format!("Error parsing hex string: {e}")))?
            .to_be_bytes();
        Ok(Self { r, g, b, a })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    #[test]
    fn alpha_is_last_and_opaque_by_default() {
        for (input, expected) in [
            ("#abc8", "#AABBCC88"),
            ("abc0", "#AABBCC00"),
            ("0b33f080", "#0B33F080"),
            ("#0B33F0FF", "#0B33F0"),
            ("#0B33F0", "#0B33F0"),
        ] {
            let color = Rgb::try_from(build_cell_token_match(input)).unwrap();
            assert_eq!(color.to_string(), expected);
        }
    }

    #[test]
    fn malformed_colors_return_errors() {
        for input in [
            "#12",
            "12345",
            "1234567",
            "123456789",
            "#000G",
            "00#11",
            "éab",
        ] {
            assert!(
                Rgb::try_from(build_cell_token_match(input)).is_err(),
                "{input}"
            );
        }
    }

    #[test]
    fn try_from_7_chars() {
        let rgb = Rgb::try_from(build_cell_token_match("#00FF11")).unwrap();
        assert_eq!(0, rgb.r);
        assert_eq!(255, rgb.g);
        assert_eq!(17, rgb.b);
    }

    #[test]
    fn try_from_6_chars() {
        let rgb = Rgb::try_from(build_cell_token_match("0B33F0")).unwrap();
        assert_eq!(11, rgb.r);
        assert_eq!(51, rgb.g);
        assert_eq!(240, rgb.b);
    }

    #[test]
    fn try_from_3_chars() {
        let rgb = Rgb::try_from(build_cell_token_match("FFF")).unwrap();
        assert_eq!(255, rgb.r);
        assert_eq!(255, rgb.g);
        assert_eq!(255, rgb.b);
    }
}
