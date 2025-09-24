mod formatters;
mod highlighting;
mod kdl_syntax;
mod writer;

pub use formatters::*;
pub use highlighting::*;
pub use kdl_syntax::*;
pub use writer::*;

use crate::error::{KqError, Result};
use crate::query::QueryResult;
use std::io::Write;

/// Output format for query results
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutputFormat {
    /// Original KDL format
    Kdl,
    /// JSON format
    Json,
    /// YAML format
    Yaml,
    /// Plain text (raw values)
    Text,
}

impl OutputFormat {
    /// Parse format from string
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "kdl" => Ok(Self::Kdl),
            "json" => Ok(Self::Json),
            "yaml" | "yml" => Ok(Self::Yaml),
            "text" | "txt" => Ok(Self::Text),
            _ => Err(KqError::unsupported_operation(format!("output format: {}", s)).into()),
        }
    }

    /// Get the default file extension for this format
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Kdl => "kdl",
            Self::Json => "json",
            Self::Yaml => "yaml",
            Self::Text => "txt",
        }
    }
}

/// Format and output query results
pub fn format_output<W: Write>(
    result: &QueryResult,
    format: OutputFormat,
    writer: &mut W,
) -> Result<()> {
    format_output_with_theme(result, format, writer, None)
}

/// Format and output query results with optional syntax highlighting
pub fn format_output_with_theme<W: Write>(
    result: &QueryResult,
    format: OutputFormat,
    writer: &mut W,
    theme: Option<Theme>,
) -> Result<()> {
    let output_writer = if let Some(theme) = theme {
        OutputWriter::with_highlighting(writer, theme)
    } else {
        OutputWriter::new(writer)
    };

    match format {
        OutputFormat::Kdl => KdlFormatter::format(result, output_writer),
        OutputFormat::Json => JsonFormatter::format(result, output_writer),
        OutputFormat::Yaml => YamlFormatter::format(result, output_writer),
        OutputFormat::Text => TextFormatter::format(result, output_writer),
    }
}

/// Format query results to a string
pub fn format_to_string(result: &QueryResult, format: OutputFormat) -> Result<String> {
    let mut buffer = Vec::new();
    format_output(result, format, &mut buffer)?;
    Ok(String::from_utf8(buffer).map_err(KqError::output_error)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_from_str() {
        assert_eq!(OutputFormat::from_str("kdl").unwrap(), OutputFormat::Kdl);
        assert_eq!(OutputFormat::from_str("json").unwrap(), OutputFormat::Json);
        assert_eq!(OutputFormat::from_str("yaml").unwrap(), OutputFormat::Yaml);
        assert_eq!(OutputFormat::from_str("yml").unwrap(), OutputFormat::Yaml);
        assert_eq!(OutputFormat::from_str("text").unwrap(), OutputFormat::Text);

        assert!(OutputFormat::from_str("invalid").is_err());
    }

    #[test]
    fn test_output_format_extension() {
        assert_eq!(OutputFormat::Kdl.extension(), "kdl");
        assert_eq!(OutputFormat::Json.extension(), "json");
        assert_eq!(OutputFormat::Yaml.extension(), "yaml");
        assert_eq!(OutputFormat::Text.extension(), "txt");
    }

    #[test]
    fn test_format_to_string_empty() {
        let result = QueryResult::Empty;
        let output = format_to_string(&result, OutputFormat::Text).unwrap();
        assert!(output.is_empty() || output.trim().is_empty());
    }

    #[test]
    fn test_format_to_string_strings() {
        let result = QueryResult::Strings(vec!["hello".to_string(), "world".to_string()]);
        let output = format_to_string(&result, OutputFormat::Text).unwrap();
        assert!(output.contains("hello"));
        assert!(output.contains("world"));
    }
}
