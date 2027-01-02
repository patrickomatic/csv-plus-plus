//! # `CodeSectionParser`
//!
//! The `CodeSectionParser` relies on the `AstParser` to parse individual expressions, but it
//! handles the parsing of functions and variables.
//!
//! It will be looking for something like:
//!
//! ```bnf
//! <var_name> := <expr>
//! ```
//!
//! or
//!
//! ```bnf
//! fn <function_name>(<fn-arg-1>, <fn-arg-2>, ...) <expr>
//! ```
//!
use super::ast_lexer::{AstLexer, Token, TokenMatch};
use super::ast_parser::AstParser;
use super::style::{parse_style, Styles};
use super::Diagnostics;
use crate::ast::{Ast, Node, VariableValue};
use crate::{ArcSourceCode, ModulePath, Result, Scope};

pub(crate) struct CodeSectionParser<'a> {
    lexer: AstLexer<'a>,
    source_code: ArcSourceCode,
}

/// A recursive descent parser which relies on `AstParser` for individual expressions.  As
/// mentioned above, the contract here is that this parser handles parsing a series of
/// function, use statements and variable assignments and delegates to `AstParser` for handling
/// expressions
impl<'a> CodeSectionParser<'a> {
    pub(crate) fn parse(
        input: &'a str,
        source_code: ArcSourceCode,
        errors: &mut Diagnostics,
    ) -> Result<(Scope, Vec<ModulePath>, Styles)> {
        let parser = CodeSectionParser {
            lexer: AstLexer::code(input, source_code.clone())
                .map_err(|e| source_code.code_syntax_error(e))?,
            source_code,
        };
        Ok(parser.parse_scope(errors))
    }

    fn parse_scope(&'a self, errors: &mut Diagnostics) -> (Scope, Vec<ModulePath>, Styles) {
        let mut scope = Scope::default();
        let mut required_modules = vec![];
        let mut styles = Styles::new();

        while let Some(next) = self.lexer.next_statement() {
            let start = next.position.line_number;
            if let Err(error) = self.statement(next, &mut scope, &mut required_modules, &mut styles)
            {
                let line = match &error {
                    crate::Error::CodeSyntaxError { parse_error, .. } => {
                        parse_error.position.line_number
                    }
                    _ => start,
                };
                errors.push(error);
                self.lexer.skip_line(line);
            }
        }
        (scope, required_modules, styles)
    }

    fn statement(
        &'a self,
        next: TokenMatch<'_>,
        scope: &mut Scope,
        required_modules: &mut Vec<ModulePath>,
        styles: &mut Styles,
    ) -> Result<()> {
        match next.token {
            Token::FunctionDefinition => {
                let (fn_name, function) = self.parse_fn_definition()?;
                scope.define_function(fn_name, function);
            }
            Token::UseModule => {
                required_modules.push(self.parse_use_module()?);
            }
            Token::Reference => {
                let assign = self.lexer.peek();
                if assign.token != Token::VarAssign {
                    let bad = if assign.position.line_number > next.position.line_number {
                        next
                    } else {
                        assign
                    };
                    return Err(bad.into_error("Expected a variable definition operator (`:=`)"));
                }
                self.lexer.next();
                if self.lexer.peek().token == Token::Style {
                    let name = next.str_match;
                    if !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                        return Err(next.into_error("Invalid style name"));
                    }
                    if styles.contains_key(name) {
                        return Err(next.into_error(format!("Duplicate style #{name}")));
                    }
                    let body = self.lexer.next();
                    // Reserve the name even if the body is malformed. References
                    // to it should not each produce a second "unknown style" error.
                    let options = styles.entry(name.to_owned()).or_default();
                    *options = parse_style(body.str_match, body.position, self.source_code.clone())
                        .map_err(|e| self.source_code.code_syntax_error(e))?;
                    return Ok(());
                }
                let var_assign = self.parse_expr()?;
                scope.define_variable(
                    next.str_match,
                    Node::var(next.str_match, VariableValue::Ast(var_assign)),
                );
            }
            _ => return Err(next.into_error("Expected a function, import, or assignment (`:=`)")),
        }
        Ok(())
    }

    /// parses `use` followed by a module name
    fn parse_use_module(&self) -> Result<ModulePath> {
        let name = self.lexer.next();
        if matches!(name.token, Token::Eof | Token::Invalid) {
            return Err(name.into_error("Expected a module name"));
        }
        name.try_into()
    }

    /// We're looking to parse a string of the form:
    ///
    /// ```ebnf
    /// 'fn' <name-ref> '(' { <arg-ref> ',' } ')' <expr>
    /// ```
    fn parse_fn_definition(&'a self) -> Result<(String, Node)> {
        // expect the function name (as a `Reference`)
        let name = match self.lexer.next() {
            TokenMatch {
                token: Token::Reference,
                str_match: r,
                ..
            } => r,
            token => return Err(token.into_error("Expected a function name")),
        };

        // expect a `(`
        match self.lexer.next() {
            TokenMatch {
                token: Token::OpenParen,
                ..
            } => (),
            token => return Err(token.into_error("Expected `(` for a function definition")),
        }

        // here we're looking for zero or more References representing the function arguments.
        // this is different than a `FunctionCall` where the arguments to the function can be
        // expressions themselves.
        let mut fn_args = vec![];
        loop {
            let next = self.lexer.next();
            match next.token {
                Token::CloseParen => break,
                Token::Comma => (),
                Token::Reference => {
                    fn_args.push(next.str_match.to_string());
                }
                _ => {
                    return Err(
                        next.into_error("Expected comma-separated function arguments or `)`")
                    )
                }
            }
        }

        let function = Node::Function {
            name: name.to_owned(),
            args: fn_args,
            body: self.parse_expr()?,
        };

        Ok((name.to_owned(), function))
    }

    fn parse_expr(&'a self) -> Result<Ast> {
        // create an `AstParser` with a reference to our lexer so it can continue consuming the
        // same stream of tokens
        AstParser::new(&self.lexer, true)
            .expr_bp(0)
            .map_err(|e| self.source_code.code_syntax_error(e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Ast;
    use crate::test_utils::*;
    use crate::*;

    fn test(input: &str) -> (Scope, Vec<ModulePath>) {
        let source_code: SourceCode = (&TestSourceCode::new("csv", input)).into();
        let mut errors = Diagnostics::default();
        let result = CodeSectionParser::parse(input, ArcSourceCode::new(source_code), &mut errors);
        let (scope, imports, _) = errors.finish(result).unwrap();
        (scope, imports)
    }

    #[test]
    fn parse_variable_assign() {
        let (scope, _) = test(r"test := 1");

        assert_eq!(scope.variables.len(), 1);
    }

    #[test]
    fn parse_variable_assign_function_call() {
        let (scope, _) = test(r"test := 2 * foo(2)");

        assert_eq!(scope.variables.len(), 1);
    }

    #[test]
    fn parse_function() {
        let (scope, _) = test("fn foo(a, b) a + b");
        let foo = scope.functions.get("foo").unwrap();

        let expected: Ast = Ast::new(Node::fn_def(
            "foo",
            &["a", "b"],
            Node::infix_fn_call(Node::reference("a"), "+", Node::reference("b")),
        ));
        assert_eq!(foo, &expected);
    }

    #[test]
    fn parse_function_without_args() {
        let (scope, _) = test("fn foo() 1 * 2");
        let foo = scope.functions.get("foo").unwrap();

        let expected: Ast = Ast::new(Node::fn_def("foo", &[], Node::infix_fn_call(1, "*", 2)));
        assert_eq!(foo, &expected);
    }

    #[test]
    fn parse_multiple_functions() {
        let (scope, _) = test(
            r"
fn foo()
    1 * 2
fn bar(a, b)
    a + b
",
        );

        assert_eq!(scope.functions.len(), 2);
    }

    #[test]
    fn parse_variables() {
        let (scope, _) = test("foo := \"bar\"");

        assert!(scope.variables.get("foo").is_some());
    }

    #[test]
    fn parse_variables_and_functions() {
        let (scope, _) = test(
            r#"
fn foo_fn() 1 * 2
fn fn_foo() "something"
foo_var := 3 * 4 + 5
fn bar_fn(a, b) a + b
bar_var := D1
"#,
        );

        assert!(scope.functions.get("foo_fn").is_some());
        assert!(scope.functions.get("fn_foo").is_some());
        assert!(scope.functions.get("bar_fn").is_some());

        assert!(scope.variables.get("foo_var").is_some());
        assert!(scope.variables.get("bar_var").is_some());
    }

    #[test]
    fn parse_use_module() {
        let (_, required_modules) = test(
            r"
use foo
",
        );

        assert_eq!(required_modules.len(), 1);
        assert_eq!(required_modules[0], ModulePath::new("foo"));
    }

    #[test]
    fn parse_use_module_multiple() {
        let (_, required_modules) = test(
            r"
use foo
use bar
",
        );

        assert_eq!(required_modules.len(), 2);
        assert_eq!(required_modules[0], ModulePath::new("foo"));
        assert_eq!(required_modules[1], ModulePath::new("bar"));
    }
}
