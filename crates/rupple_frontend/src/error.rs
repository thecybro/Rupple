use std::path::PathBuf;

use crate::{LexDiagnostic, ParseDiagnostic, Span, TypeDiagnostic};

/// A failure while resolving the source files that form a crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleLoadError {
    /// The provider could not read the requested path. The span, when present,
    /// points to the `mod` declaration that requested it; the root has none.
    Source {
        requested_path: PathBuf,
        message: String,
        span: Option<Span>,
    },
    /// A file was encountered again while it was still on the recursive load
    /// chain. The span points to the declaration that closes the cycle.
    Cycle {
        canonical_path: PathBuf,
        span: Option<Span>,
    },
    /// The same canonical source file was requested more than once in a crate.
    DuplicateSource {
        canonical_path: PathBuf,
        span: Option<Span>,
    },
    /// The loader's own reserved-module bookkeeping was inconsistent. This is
    /// an implementation failure, not an error in the user's source program.
    InternalInvariant { message: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum FrontendError {
    Lex(LexDiagnostic),
    Parse(ParseDiagnostic),
    ModuleLoad(ModuleLoadError),
    TypeCheck(TypeDiagnostic),
}

pub type Result<T> = std::result::Result<T, FrontendError>;

impl From<LexDiagnostic> for FrontendError {
    fn from(error: LexDiagnostic) -> FrontendError {
        FrontendError::Lex(error)
    }
}

impl From<ParseDiagnostic> for FrontendError {
    fn from(error: ParseDiagnostic) -> FrontendError {
        FrontendError::Parse(error)
    }
}

impl From<TypeDiagnostic> for FrontendError {
    fn from(error: TypeDiagnostic) -> FrontendError {
        FrontendError::TypeCheck(error)
    }
}
