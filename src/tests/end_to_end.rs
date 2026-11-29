#![cfg(test)]

use rupple_frontend::{
    RuppleFrontendError,  
    TypeDiagnostic, 
    TypeError, 
    
    ArithmeticOp, 
    SourceFile, 
    Type, 
    Span, 
    checked_program
};

#[test]
fn checker_rejects_non_integer_addition() {
    let file = SourceFile::new("sample.rpl", "let x = false + 2;");
    let result = checked_program(&file);

    assert_eq!(
        result,
        Err(RuppleFrontendError::TypeCheck(
            TypeDiagnostic {
                node: TypeError::InvalidArithmeticOperation{
                    left: Type::Bool,
                    operator: ArithmeticOp::Add,
                    right: Type::Int
                },
                span: Span {
                    start: 8,
                    end: 17
                }
            }
        ))
    )
}
