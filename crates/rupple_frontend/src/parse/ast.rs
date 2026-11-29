use crate::language::{ArithmeticOp, AssignOp, ComparisonOp, Type, UnaryFixity, UnaryOp};

use super::BooleanVal;
use crate::source::Spanned;

/// Expression and Statement kinds with spans
pub type RawExpr = Spanned<RawExprKind>;
pub type RawStmt = Spanned<RawStmtKind>;

pub type RawName = Spanned<String>;

/// Syntax tree produced directly by the parser.
///
/// Raw nodes may still refer to undeclared names, contain invalid type
/// combinations, and call unknown functions. They must be checked by the
/// semantic phase before being passed to a backend.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum RawExprKind {
    Unit,
    Integer(i64),
    Float(f64),
    String(String),
    Identifier(String),
    Boolean(BooleanVal),
    Comparison {
        left: Box<RawExpr>,
        operator: ComparisonOp,
        right: Box<RawExpr>,
    },
    Arithmetic {
        left: Box<RawExpr>,
        operator: ArithmeticOp,
        right: Box<RawExpr>,
    },
    Unary {
        operator: UnaryOp,
        operand: Box<RawExpr>,
        fixity: UnaryFixity,
    },
    FunctionCall {
        name: RawName,
        arguments: Box<[RawExpr]>,
    },
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum RawStmtKind {
    Let {
        identifier: RawName,
        mutable: bool,
        annotation: Option<Type>,
        expression: RawExpr,
    },
    Assign {
        identifier: RawName,
        operator: AssignOp,
        expression: RawExpr,
    },
    If {
        condition: RawExpr,
        body: Box<[RawStmt]>,
    },
    While {
        condition: RawExpr,
        body: Box<[RawStmt]>,
    },
    Function {
        name: RawName,
        parameters: Box<[RawFunctionParameter]>,
        return_type: Type,
        body: Box<[RawStmt]>,
    },
    Return(RawExpr),
    Expression(RawExpr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct RawFunctionParameter {
    pub name: RawName,
    pub data_type: Type,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RawProgram {
    pub ast: Box<[RawStmt]>,
}
