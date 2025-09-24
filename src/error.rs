use miette::{Diagnostic, NamedSource, SourceSpan};
use std::path::PathBuf;
use thiserror::Error;

pub type Result<T> = miette::Result<T>;

#[derive(Error, Debug, Diagnostic)]
pub enum KqError {
    #[error("Failed to read file: {path}")]
    IoError {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Failed to parse KDL document")]
    #[diagnostic(code(kq::parse_error), help("Check your KDL syntax for errors"))]
    ParseError {
        #[from]
        #[diagnostic_source]
        source: kdl::KdlError,
    },

    #[error("Invalid query syntax")]
    #[diagnostic(
        code(kq::query_error),
        help("Query should start with '.' and use valid selectors")
    )]
    QueryError {
        #[source_code]
        src: NamedSource<String>,
        #[label("Invalid syntax here")]
        span: SourceSpan,
        message: String,
    },

    #[error("Query execution failed")]
    #[diagnostic(
        code(kq::execution_error),
        help("Check that your query targets exist in the document")
    )]
    ExecutionError { message: String },

    #[error("Output formatting failed")]
    #[diagnostic(
        code(kq::output_error),
        help("Check that the output format is valid for the selected data")
    )]
    OutputError {
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    #[error("Unsupported operation")]
    #[diagnostic(code(kq::unsupported), help("This operation is not yet implemented"))]
    UnsupportedOperation { operation: String },
}

impl KqError {
    pub fn query_error(input: &str, span: SourceSpan, message: String) -> Self {
        Self::QueryError {
            src: NamedSource::new("query", input.to_string()),
            span,
            message,
        }
    }

    pub fn execution_error(message: impl Into<String>) -> Self {
        Self::ExecutionError {
            message: message.into(),
        }
    }

    pub fn output_error(source: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self::OutputError {
            source: Box::new(source),
        }
    }

    pub fn unsupported_operation(operation: impl Into<String>) -> Self {
        Self::UnsupportedOperation {
            operation: operation.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_query_error_creation() {
        let error = KqError::query_error("invalid query", (0, 7).into(), "Bad syntax".to_string());

        match error {
            KqError::QueryError { message, .. } => {
                assert_eq!(message, "Bad syntax");
            }
            _ => panic!("Wrong error type"),
        }
    }

    #[test]
    fn test_execution_error_creation() {
        let error = KqError::execution_error("Node not found");

        match error {
            KqError::ExecutionError { message } => {
                assert_eq!(message, "Node not found");
            }
            _ => panic!("Wrong error type"),
        }
    }

    #[test]
    fn test_io_error_creation() {
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
        let error = KqError::IoError {
            path: PathBuf::from("/test/path"),
            source: io_error,
        };

        match error {
            KqError::IoError { path, .. } => {
                assert_eq!(path, PathBuf::from("/test/path"));
            }
            _ => panic!("Wrong error type"),
        }
    }

    #[test]
    fn test_output_error_creation() {
        let source_error = std::io::Error::new(std::io::ErrorKind::BrokenPipe, "Broken pipe");
        let error = KqError::output_error(source_error);

        match error {
            KqError::OutputError { .. } => {
                // Success - error created correctly
            }
            _ => panic!("Wrong error type"),
        }
    }

    #[test]
    fn test_unsupported_operation_creation() {
        let error = KqError::unsupported_operation("complex_filter");

        match error {
            KqError::UnsupportedOperation { operation } => {
                assert_eq!(operation, "complex_filter");
            }
            _ => panic!("Wrong error type"),
        }
    }

    #[test]
    fn test_error_display() {
        let error = KqError::execution_error("Test message");
        let display = format!("{}", error);
        assert!(display.contains("Query execution failed"));
    }

    #[test]
    fn test_error_debug() {
        let error = KqError::execution_error("Test message");
        let debug = format!("{:?}", error);
        assert!(debug.contains("ExecutionError"));
        assert!(debug.contains("Test message"));
    }

    #[test]
    fn test_query_error_with_span() {
        let error =
            KqError::query_error("test.query", (5, 5).into(), "Invalid selector".to_string());

        match error {
            KqError::QueryError { span, message, .. } => {
                assert_eq!(span.offset(), 5);
                assert_eq!(span.len(), 5);
                assert_eq!(message, "Invalid selector");
            }
            _ => panic!("Wrong error type"),
        }
    }

    #[test]
    fn test_miette_diagnostic_properties() {
        use miette::Diagnostic;

        let error = KqError::query_error("test", (0, 1).into(), "Test".to_string());
        assert!(error.code().is_some());
        assert_eq!(error.code().unwrap().to_string(), "kq::query_error");
        assert!(error.help().is_some());
    }
}
