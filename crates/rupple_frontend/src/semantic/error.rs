use crate::{RawExpr, Span, Spanned, UnaryFixity};

use crate::{
    ArithmeticOp, Type,
    language::{ComparisonOp, UnaryOp},
};

pub type TypeDiagnostic = Spanned<TypeError>;

pub(super) type Result<T> = std::result::Result<T, TypeDiagnostic>;

pub(crate) fn type_diagnostic(node: TypeError, span: Span) -> TypeDiagnostic {
    TypeDiagnostic { node, span }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TypeError {
    UndefinedVariable(String),

    UndefinedFunction(String),

    UndefinedModule(String),

    PrivateModule(String),

    PrivateFunction(String),

    DuplicateVariable(String),

    DuplicateFunctionDeclaration(String),

    InvalidMutationTarget,

    ImmutableAssignment(String),

    UnsupportedExpression(RawExpr),

    TypeMismatch {
        expected: Type,
        found: Type,
    },

    InvalidArithmeticOperation {
        left: Type,
        operator: ArithmeticOp,
        right: Type,
    },

    InvalidComparisonOperation {
        left: Type,
        operator: ComparisonOp,
        right: Type,
    },

    InvalidUnaryOperation {
        operator: UnaryOp,
        found: Type,
        fixity: UnaryFixity,
    },

    ConditionMustBeBoolean {
        found: Type,
    },

    WrongArgumentCount {
        expected: usize,
        found: usize,
    },

    InvalidArgumentType {
        parameter: usize,
        expected: Type,
        found: Type,
    },

    ReturnOutsideFunction,
    StatementOutsideFunction,

    InvalidReturnType {
        expected: Type,
        found: Type,
    },
}
