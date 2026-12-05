pub use rupple_diagnostics::{
    DiagCtx, Diagnostic, SourceFile, SourceId, SourceLocation, SourceMap, Span, Spanned,
};

pub(crate) fn span(source: SourceId, start: usize, end: usize) -> Span {
    Span { source, start, end }
}

pub(crate) fn spanned<T>(node: T, span: Span) -> Spanned<T> {
    Spanned { node, span }
}
