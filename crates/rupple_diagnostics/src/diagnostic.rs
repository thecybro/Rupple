
use crate::source::Span;

/// Severity of the diagnostic to be created
/// Note that this will later influence how the renderer
/// renders the diagnostic
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

/// Whether or not the current diagnostic is a primary focus
/// This also influences the renderer
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelStyle {
    Primary,
    Secondary,
}

/// Data related to the label itself
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    pub span: Span,
    pub message: String,
    pub style: LabelStyle,
}

/// The main diagnostic struct
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: Option<String>,
    pub message: String,
    pub labels: Vec<Label>,
    pub notes: Vec<String>,
    pub helps: Vec<String>,
}

/// Note that the methods taking `mut self` consume the diagnostic you might have
/// had before and return the modified one
/// 
/// Here, each method (unless it returns other than Self) returns the whole modified 
/// Diagnostic 
impl Diagnostic {
    /// Creates a new error diagnostic
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            code: None,
            message: message.into(),
            labels: Vec::new(),
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    /// Adds the code to the diagnostic
    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Adds a label as primary to the diagnostic
    pub fn primary_label(
        mut self,
        span: Span,
        message: impl Into<String>,
    ) -> Self {
        self.labels.push(Label {
            span,
            message: message.into(),
            style: LabelStyle::Primary
        });
        self
    }

    /// Adds a label as secondary to the diagnostic
    pub fn secondary_label(
        mut self,
        span: Span,
        message: impl Into<String>,
    ) -> Self {
        self.labels.push(Label {
            span,
            message: message.into(),
            style: LabelStyle::Secondary
        });
        self
    }

    /// Adds note to the diagnostic
    pub fn note(mut self, message: impl Into<String>) -> Self {
        self.notes.push(message.into());
        self
    }

    /// Adds help message to the diagnostic
    pub fn help(mut self, message: impl Into<String>) -> Self {
        self.helps.push(message.into());
        self
    }
}