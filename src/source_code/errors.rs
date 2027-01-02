//! It's common that we want to create errors with references to data that the `SourceCode` owns.
//! In which case it makes sense to add some helper functions to do that
use super::{LineNumber, SourceCode};
use crate::error::{BadInput, EvalError, ParseError};
use crate::Error;
use colored::Colorize;
use csvp::SourcePosition;

// how many lines above (and below) we'll show as context when highlighting error messages
const LINES_IN_ERROR_CONTEXT: LineNumber = 3;

impl SourceCode {
    pub(crate) fn code_syntax_error(&self, parse_error: ParseError) -> Error {
        Error::CodeSyntaxError {
            filename: self.filename.clone(),
            parse_error: Box::new(parse_error),
        }
    }

    pub(crate) fn cell_syntax_error(&self, parse_error: ParseError, address: a1::Address) -> Error {
        Error::CellSyntaxError {
            filename: self.filename.clone(),
            parse_error: Box::new(parse_error),
            address,
        }
    }

    pub(crate) fn eval_error(&self, eval_error: EvalError, address: Option<a1::Address>) -> Error {
        Error::EvalError {
            filename: self.filename.clone(),
            eval_error: Box::new(eval_error),
            address,
        }
    }

    pub(crate) fn csv_error_to_parse_error(&self, error: csvp::Error) -> ParseError {
        match error {
            csvp::Error::ParseError {
                bad_input,
                message,
                position,
            } => ParseError {
                bad_input,
                highlighted_lines: self.highlight_line(position),
                message,
                position,
                possible_values: None,
            },
        }
    }

    pub(crate) fn parse_error<S: Into<String>>(
        &self,
        bad_input: &impl BadInput,
        message: S,
    ) -> ParseError {
        let position = bad_input.position();

        ParseError {
            bad_input: bad_input.to_string(),
            highlighted_lines: self.highlight_line(position),
            message: message.into(),
            position,
            possible_values: None,
        }
    }

    pub(crate) fn parse_error_with_possible_values<S: Into<String>>(
        &self,
        bad_input: &impl BadInput,
        message: S,
        // TODO: make this a slice
        possible_values: Vec<String>,
    ) -> ParseError {
        let mut parse_error = self.parse_error(bad_input, message);
        parse_error.possible_values = Some(possible_values);
        parse_error
    }

    /// Given a line number and character offset, return an array of `String`s that can be rendered
    /// for a friendly message for debugging (that highlights the line and character in question).
    fn highlight_line(&self, position: SourcePosition) -> Vec<String> {
        let line_number = position.line_number;
        let line_offset = position.line_offset;
        let starts = self.line_starts.get_or_init(|| {
            std::iter::once(0)
                .chain(
                    self.original
                        .match_indices('\n')
                        .map(|(offset, _)| offset + 1),
                )
                .collect()
        });
        if line_number >= self.lines {
            return Vec::new();
        }
        let first = line_number.saturating_sub(LINES_IN_ERROR_CONTEXT);
        let width = (line_number + LINES_IN_ERROR_CONTEXT).to_string().len();
        let Some(context) = starts
            .get(first)
            .and_then(|&offset| self.original.get(offset..))
        else {
            return Vec::new();
        };
        let mut output = Vec::new();
        for (index, line) in context
            .lines()
            .take(line_number - first + LINES_IN_ERROR_CONTEXT + 1)
            .enumerate()
        {
            let number = first + index + 1;
            if first + index == line_number {
                output.push(format!(" {number: <width$}: {}", line.bright_red()));
                let caret = format!("{}^", "-".repeat(line_offset)).yellow();
                output.push(format!(" {: <width$}: {caret}", " "));
            } else {
                output.push(format!(" {number: <width$}: {}", line.dimmed()));
            }
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_line() {
        let source_code = SourceCode::new(
            "
# A comment

var := 1
other_var := 42

something {
    foo: bar
}
---
foo,bar,baz
            ",
            "test.csvpp",
        );

        let highlighted_lines = source_code.highlight_line((5, 7).into());
        assert_eq!(highlighted_lines.len(), 8);
        assert!(highlighted_lines[3].contains("foo: bar"));
        assert!(highlighted_lines[4].contains("----^"));
    }

    #[test]
    fn highlight_line_at_top() {
        let source_code = SourceCode::new(
            "# A comment

var := 1
other_var := 42

something {
    foo: bar
}
---
foo,bar,baz
            ",
            "test.csvpp",
        );

        let highlighted_lines = source_code.highlight_line((5, 0).into());
        assert_eq!(highlighted_lines.len(), 5);
        assert!(highlighted_lines[0].contains("# A comment"));
        assert!(highlighted_lines[4].contains("other_var"));
    }
}
