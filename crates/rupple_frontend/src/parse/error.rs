use crate::{Span, Spanned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexError {
    InvalidCharacter(char),
    UnterminatedString(Option<char>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    InvalidStatementOutsideFunction(String),
    InvalidStatement(String),
    Eof(String),
    InvalidToken(String),
    Type(String),
    TokenExpected(String),
    NotAKeyword(String),
    KeywordNotSupported(String),
    UnsupportedConditionalStatement(String),
    StringToF64(String),
    StringToI64(String),
}

pub type LexDiagnostic = Spanned<LexError>;
pub type ParseDiagnostic = Spanned<ParseError>;

pub type LexResult<T> = std::result::Result<T, LexDiagnostic>;
pub type ParseResult<T> = std::result::Result<T, ParseDiagnostic>;

pub(super) fn lex_diagnostic(node: LexError, span: Span) -> LexDiagnostic {
    LexDiagnostic { node, span }
}

pub(super) fn parse_diagnostic(node: ParseError, span: Span) -> ParseDiagnostic {
    ParseDiagnostic { node, span }
}
