//! # `AstLexer`
//!
use super::TokenMatcher;
use crate::error::ParseResult;
use crate::{ArcSourceCode, CharOffset, LineNumber};
use csvp::Field;
use std::cell::RefCell;

mod token;
mod token_library;
mod token_match;
mod unknown_token;

pub(crate) use token::Token;
pub(crate) use token_library::TokenLibrary;
pub(crate) use token_match::TokenMatch;
pub(crate) use unknown_token::UnknownToken;

pub(crate) struct AstLexer<'a> {
    tokens: RefCell<Vec<TokenMatch<'a>>>,
    lines: LineNumber,
    eof_position: CharOffset,
    source_code: ArcSourceCode,
    // TODO: maybe it should be `Option<&'a Field>`
    field: Option<Field>,
}

/// For better or worse the tokens are not mutually exclusive - some of them are subsets of another
/// (for example 555.55 could be matched by both float and integer (integer can just match the first
/// part of it)) so it's important float is first. Another example is comments - they have to be
/// stripped out first
fn matchers_ordered(tl: &TokenLibrary) -> [&TokenMatcher<Token>; 17] {
    [
        &tl.newline,
        &tl.comment,
        &tl.style,
        &tl.double_quoted_string,
        &tl.fn_def,
        &tl.use_module,
        &tl.var_assign,
        &tl.comma,
        &tl.close_paren,
        &tl.open_paren,
        &tl.operator,
        &tl.code_section_eof,
        // float has to be happen before integer!  it needs to greedy match 1.5, where integer will
        // also match the first part 1, but not the rest
        &tl.float,
        &tl.integer,
        &tl.boolean_true,
        &tl.boolean_false,
        &tl.reference,
    ]
}

fn starts_declaration(token: Token, rest: &str, library: &TokenLibrary) -> bool {
    matches!(token, Token::FunctionDefinition | Token::UseModule)
        || (token == Token::Reference && library.var_assign.try_match(rest).is_some())
}

impl<'a> AstLexer<'a> {
    pub(crate) fn new(
        input: &'a str,
        field: Option<Field>,
        source_code: ArcSourceCode,
    ) -> ParseResult<AstLexer<'a>> {
        Self::lex(input, field, source_code, false)
    }

    pub(super) fn code(input: &'a str, source_code: ArcSourceCode) -> ParseResult<Self> {
        Self::lex(input, None, source_code, true)
    }

    fn lex(
        input: &'a str,
        field: Option<Field>,
        source_code: ArcSourceCode,
        code: bool,
    ) -> ParseResult<Self> {
        let token_library = TokenLibrary::library();
        let mut line_number = 0;
        let mut line_offset = 0;

        let mut tokens: Vec<TokenMatch> = vec![];
        let input = input.trim_end();
        let mut p = if let Some(input) = input.strip_prefix('=') {
            line_offset += 1;
            input
        } else {
            input
        };

        let mut last_end: Option<csvp::SourcePosition> = None;
        while !p.is_empty() {
            let matched = matchers_ordered(token_library)
                .into_iter()
                .find_map(|matcher| matcher.try_match(p).map(|m| (matcher.0, m)));
            let Some((token, m)) = matched else {
                if !code {
                    return Err(UnknownToken {
                        bad_input: p.to_string(),
                        position: (line_offset, line_number).into(),
                        field,
                        source_code,
                    }
                    .into());
                }
                // Defer lexical errors to the statement parser. Keep earlier
                // tokens, then restart at the first newline after the bad token.
                let (bad, rest) = p.split_once('\n').unwrap_or((p, ""));
                let trimmed = bad.trim_start();
                tokens.push(TokenMatch {
                    token: Token::Invalid,
                    str_match: trimmed,
                    position: (line_offset + bad.len() - trimmed.len(), line_number).into(),
                    field: None,
                    source_code: source_code.clone(),
                });
                last_end = Some((line_offset + bad.len(), line_number).into());
                p = rest;
                line_number += 1;
                line_offset = 0;
                continue;
            };
            let (consumed, rest) = p.split_at(m.len_full_match);
            p = rest;
            let position: csvp::SourcePosition =
                (line_offset + m.len_leading_whitespace, line_number).into();
            if let Some((_, tail)) = consumed.rsplit_once('\n') {
                line_number += consumed.matches('\n').count();
                line_offset = tail.len();
            } else {
                line_offset += consumed.len();
            }
            if matches!(token, Token::Newline | Token::Comment) {
                continue;
            }

            // Give each new declaration a local EOF so a missing operand or
            // closing parenthesis can't consume the next statement.
            if code && starts_declaration(token, rest, token_library) {
                if let Some(end) = last_end.filter(|end| end.line_number < position.line_number) {
                    tokens.push(TokenMatch {
                        token: Token::Eof,
                        str_match: "end of statement",
                        position: end,
                        field: None,
                        source_code: source_code.clone(),
                    });
                }
            }
            tokens.push(TokenMatch {
                token,
                str_match: m.str_match,
                position,
                field: field.clone(),
                source_code: source_code.clone(),
            });
            last_end = Some((line_offset, line_number).into());
        }

        tokens.reverse();

        Ok(AstLexer {
            tokens: RefCell::new(tokens),
            eof_position: line_offset,
            lines: line_number,
            field,
            source_code,
        })
    }

    /// Only the outer code parser can cross declaration boundaries.
    pub(super) fn next_statement(&self) -> Option<TokenMatch<'_>> {
        let mut tokens = self.tokens.borrow_mut();
        while let Some(token) = tokens.pop() {
            if token.token != Token::Eof {
                return Some(token);
            }
        }
        None
    }

    pub(super) fn skip_line(&self, line: LineNumber) {
        let mut tokens = self.tokens.borrow_mut();
        while tokens
            .last()
            .is_some_and(|t| t.position.line_number <= line)
        {
            tokens.pop();
        }
    }

    /// Consume and return the next `TokenMatch`
    pub(super) fn next(&self) -> TokenMatch<'_> {
        self.tokens.borrow_mut().pop().unwrap_or_else(|| self.eof())
    }

    /// Return but do not consume the next `TokenMatch`
    pub(super) fn peek(&self) -> TokenMatch<'_> {
        match self.tokens.borrow().last() {
            Some(t) => (*t).clone(),
            None => self.eof(),
        }
    }

    fn eof(&self) -> TokenMatch<'_> {
        TokenMatch {
            token: Token::Eof,
            str_match: "",
            position: (self.eof_position, self.lines).into(),
            field: self.field.clone(),
            source_code: self.source_code.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::*;

    macro_rules! assert_token_match_eq {
        ($lexer:ident, $token:path, $str_match:expr, $line_number:expr, $line_offset:expr) => {{
            {
                let _tok = $lexer.next();
                assert_eq!(_tok.token, $token);
                assert_eq!(_tok.str_match, $str_match);
                assert_eq!(_tok.position.line_number, $line_number);
                assert_eq!(_tok.position.line_offset, $line_offset);
            }
        }};
    }

    #[test]
    fn lexer_new() {
        let lexer = AstLexer::new(
            "foo bar,\"a\",123 \n(d, b) + * 0.25",
            None,
            build_source_code(),
        )
        .unwrap();

        assert_token_match_eq!(lexer, Token::Reference, "foo", 0, 0);
        assert_token_match_eq!(lexer, Token::Reference, "bar", 0, 4);
        assert_token_match_eq!(lexer, Token::Comma, ",", 0, 7);
        assert_token_match_eq!(lexer, Token::DoubleQuotedString, "\"a\"", 0, 8);
        assert_token_match_eq!(lexer, Token::Comma, ",", 0, 11);
        assert_token_match_eq!(lexer, Token::Integer, "123", 0, 12);
        assert_token_match_eq!(lexer, Token::OpenParen, "(", 1, 0);
        assert_token_match_eq!(lexer, Token::Reference, "d", 1, 1);
        assert_token_match_eq!(lexer, Token::Comma, ",", 1, 2);
        assert_token_match_eq!(lexer, Token::Reference, "b", 1, 4);
        assert_token_match_eq!(lexer, Token::CloseParen, ")", 1, 5);
        assert_token_match_eq!(lexer, Token::Operator, "+", 1, 7);
        assert_token_match_eq!(lexer, Token::Operator, "*", 1, 9);
        assert_token_match_eq!(lexer, Token::Float, "0.25", 1, 11);
        assert_token_match_eq!(lexer, Token::Eof, "", 1, 15);
        assert_token_match_eq!(lexer, Token::Eof, "", 1, 15);
    }

    #[test]
    fn lexer_new_comment() {
        let lexer =
            AstLexer::new("# this is a comment\na_ref\n", None, build_source_code()).unwrap();

        assert_token_match_eq!(lexer, Token::Reference, "a_ref", 1, 0);
        assert_token_match_eq!(lexer, Token::Eof, "", 1, 5);
    }

    #[test]
    fn lexer_new_newlines() {
        let lexer = AstLexer::new("\n foo \n bar", None, build_source_code()).unwrap();

        assert_token_match_eq!(lexer, Token::Reference, "foo", 1, 1);
        assert_token_match_eq!(lexer, Token::Reference, "bar", 2, 1);
    }

    #[test]
    fn lexer_peek() {
        let lexer = AstLexer::new("foo (bar) + baz", None, build_source_code()).unwrap();

        assert_eq!(lexer.peek().token, Token::Reference);
        assert_eq!(lexer.peek().str_match, "foo");
        assert_eq!(lexer.peek().token, Token::Reference);
        assert_eq!(lexer.peek().str_match, "foo");
        assert_eq!(lexer.peek().token, Token::Reference);
        assert_eq!(lexer.peek().str_match, "foo");
    }

    #[test]
    fn lexer_starts_with_equals() {
        let lexer = AstLexer::new("=foo (bar) + baz", None, build_source_code()).unwrap();
        assert_token_match_eq!(lexer, Token::Reference, "foo", 0, 1);
    }
}
