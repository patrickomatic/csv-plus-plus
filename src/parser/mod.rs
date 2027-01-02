pub(crate) mod ast_lexer;
pub(crate) mod ast_parser;
pub(crate) mod cell_lexer;
pub(crate) mod cell_parser;
pub(crate) mod code_section_parser;

pub(crate) mod style;
mod token_input;
pub(crate) use token_input::TokenInput;

mod token_matcher;
pub(crate) use token_matcher::TokenMatcher;

use crate::{Error, Result};

/// Keep partial results local to parsing. Nothing can be evaluated or cached
/// until the module has passed this check.
#[derive(Default)]
pub(crate) struct Diagnostics(Vec<Error>);

impl Diagnostics {
    pub(crate) fn push(&mut self, error: Error) {
        self.0.push(error);
    }

    pub(crate) fn finish<T>(mut self, result: Result<T>) -> Result<T> {
        if self.0.is_empty() {
            return result;
        }
        if let Err(error) = result {
            self.push(error);
        }
        if self.0.len() == 1 {
            if let Some(error) = self.0.pop() {
                return Err(error);
            }
        }
        Err(Error::SyntaxErrors(self.0))
    }
}
