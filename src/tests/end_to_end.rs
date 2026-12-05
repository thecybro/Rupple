use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rupple_frontend::{
    ArithmeticOp, DiagCtx, FrontendError, LoadedSource, SourceLoadError, SourceProvider, Type,
    TypeError, checked_crate,
};

use crate::{Error, Interpreter, Value, run_from_source};

#[test]
fn runs_source_through_frontend_and_interpreter_and_returns_main_value() {
    let source = r#"
        fn main() -> int {
            let mut result = add(2, 3);
            result += 4;
            if result > 5 {
                result = result - 1;
            }
            return result;
        }

        fn add(a: int, b: int) -> int {
            return a + b;
        }
    "#;

    assert_eq!(run_from_source("sample.rpl", source), Ok(Value::Integer(8)));
}

#[test]
fn qualified_call_resolves_module_and_executes_function() {
    struct Sources(HashMap<PathBuf, String>);

    impl SourceProvider for Sources {
        fn load(&mut self, requested_path: &Path) -> Result<LoadedSource, SourceLoadError> {
            let Some(text) = self.0.get(requested_path).cloned() else {
                return Err(SourceLoadError {
                    message: format!("missing test source {}", requested_path.display()),
                });
            };
            Ok(LoadedSource {
                path: requested_path.to_path_buf(),
                text,
            })
        }
    }

    let root = PathBuf::from("app/main.rpl");
    let mut sources = Sources(HashMap::from([
        (
            root.clone(),
            "mod math; fn main() -> int { return math::add(2, 3); }".to_string(),
        ),
        (
            PathBuf::from("app/math.rpl"),
            "pub fn add(a: int, b: int) -> int { return a + b; }".to_string(),
        ),
    ]));
    let mut diag_ctx = DiagCtx::new();
    let typed = checked_crate(&root, &mut sources, &mut diag_ctx)
        .expect("qualified module call should type check");

    assert_eq!(Interpreter::new().evaluate(&typed), Ok(Value::Integer(5)));
}

#[test]
fn frontend_error_retains_a_precise_source_span() {
    let source = "fn main() -> int { return false + 2; }";

    let error = run_from_source("bad.rpl", source).expect_err("bool + int must be rejected");
    let Error::Frontend(FrontendError::TypeCheck(diagnostic)) = error else {
        panic!("expected a type-check diagnostic, got {error:?}");
    };

    assert_eq!(
        diagnostic.node,
        TypeError::InvalidArithmeticOperation {
            left: Type::Bool,
            operator: ArithmeticOp::Add,
            right: Type::Int,
        }
    );
    assert_eq!(
        &source[diagnostic.span.start..diagnostic.span.end],
        "false + 2"
    );
}
