use crate::error::{KqError, Result};
use crate::output::OutputWriter;
use crate::query::QueryResult;
use kdl::{KdlDocument, KdlNode, KdlValue};
use serde_json::{Map, Value as JsonValue};
use std::io::Write;

/// Trait for formatting query results
pub trait Formatter {
    fn format<W: Write>(result: &QueryResult, writer: OutputWriter<W>) -> Result<()>;
}

/// KDL format output
pub struct KdlFormatter;

impl Formatter for KdlFormatter {
    fn format<W: Write>(result: &QueryResult, mut writer: OutputWriter<W>) -> Result<()> {
        match result {
            QueryResult::Nodes(nodes) => {
                if writer.has_highlighting() {
                    // Use syntax highlighting for KDL output
                    crate::output::KdlSyntaxWriter::write_nodes(nodes, &mut writer)?;
                } else {
                    // Fallback to plain KDL output
                    let mut doc = KdlDocument::new();
                    for node in nodes {
                        doc.nodes_mut().push(node.clone());
                    }
                    writer.write_str(&doc.to_string())?;
                }
            }
            QueryResult::Values(values) => {
                if writer.has_highlighting() {
                    crate::output::KdlSyntaxWriter::write_values(values, &mut writer)?;
                } else {
                    for (i, value) in values.iter().enumerate() {
                        if i > 0 {
                            writer.write_str("\n")?;
                        }
                        writer.write_str(&format_kdl_value(value))?;
                    }
                    if !values.is_empty() {
                        writer.write_str("\n")?;
                    }
                }
            }
            QueryResult::Strings(strings) => {
                for (i, s) in strings.iter().enumerate() {
                    if i > 0 {
                        writer.write_str("\n")?;
                    }
                    if writer.has_highlighting() {
                        writer.write_string_literal(&format!("\"{}\"", escape_string(s)))?;
                    } else {
                        writer.write_str(&format!("\"{}\"", escape_string(s)))?;
                    }
                }
                if !strings.is_empty() {
                    writer.write_str("\n")?;
                }
            }
            QueryResult::Empty => {
                // Output nothing for empty results
            }
        }
        Ok(())
    }
}

/// JSON format output
pub struct JsonFormatter;

impl Formatter for JsonFormatter {
    fn format<W: Write>(result: &QueryResult, mut writer: OutputWriter<W>) -> Result<()> {
        let json_value = match result {
            QueryResult::Nodes(nodes) => {
                let json_nodes: Vec<JsonValue> =
                    nodes.iter().map(node_to_json).collect::<Result<Vec<_>>>()?;
                JsonValue::Array(json_nodes)
            }
            QueryResult::Values(values) => {
                let json_values: Vec<JsonValue> = values
                    .iter()
                    .map(kdl_value_to_json)
                    .collect::<Result<Vec<_>>>()?;
                JsonValue::Array(json_values)
            }
            QueryResult::Strings(strings) => {
                let json_strings: Vec<JsonValue> = strings
                    .iter()
                    .map(|s| JsonValue::String(s.clone()))
                    .collect();
                JsonValue::Array(json_strings)
            }
            QueryResult::Empty => JsonValue::Array(vec![]),
        };

        let json_str = serde_json::to_string_pretty(&json_value).map_err(KqError::output_error)?;
        writer.write_str(&json_str)?;
        writer.write_str("\n")?;
        Ok(())
    }
}

/// YAML format output
pub struct YamlFormatter;

impl Formatter for YamlFormatter {
    fn format<W: Write>(result: &QueryResult, mut writer: OutputWriter<W>) -> Result<()> {
        let json_value = match result {
            QueryResult::Nodes(nodes) => {
                let json_nodes: Vec<JsonValue> =
                    nodes.iter().map(node_to_json).collect::<Result<Vec<_>>>()?;
                JsonValue::Array(json_nodes)
            }
            QueryResult::Values(values) => {
                let json_values: Vec<JsonValue> = values
                    .iter()
                    .map(kdl_value_to_json)
                    .collect::<Result<Vec<_>>>()?;
                JsonValue::Array(json_values)
            }
            QueryResult::Strings(strings) => {
                let json_strings: Vec<JsonValue> = strings
                    .iter()
                    .map(|s| JsonValue::String(s.clone()))
                    .collect();
                JsonValue::Array(json_strings)
            }
            QueryResult::Empty => JsonValue::Array(vec![]),
        };

        let yaml_str = serde_yaml::to_string(&json_value).map_err(KqError::output_error)?;
        writer.write_str(&yaml_str)?;
        Ok(())
    }
}

/// Plain text format output
pub struct TextFormatter;

impl Formatter for TextFormatter {
    fn format<W: Write>(result: &QueryResult, mut writer: OutputWriter<W>) -> Result<()> {
        match result {
            QueryResult::Nodes(nodes) => {
                for (i, node) in nodes.iter().enumerate() {
                    if i > 0 {
                        writer.write_str("\n")?;
                    }
                    writer.write_str(node.name().value())?;
                }
                if !nodes.is_empty() {
                    writer.write_str("\n")?;
                }
            }
            QueryResult::Values(values) => {
                for (i, value) in values.iter().enumerate() {
                    if i > 0 {
                        writer.write_str("\n")?;
                    }
                    write!(writer, "{}", value)?;
                }
                if !values.is_empty() {
                    writer.write_str("\n")?;
                }
            }
            QueryResult::Strings(strings) => {
                for (i, s) in strings.iter().enumerate() {
                    if i > 0 {
                        writer.write_str("\n")?;
                    }
                    writer.write_str(s)?;
                }
                if !strings.is_empty() {
                    writer.write_str("\n")?;
                }
            }
            QueryResult::Empty => {
                // Output nothing for empty results
            }
        }
        Ok(())
    }
}

// Helper functions

fn format_kdl_value(value: &KdlValue) -> String {
    match value {
        KdlValue::String(s) => format!("\"{}\"", escape_string(s)),
        other => other.to_string(),
    }
}

fn escape_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn node_to_json(node: &KdlNode) -> Result<JsonValue> {
    let mut obj = Map::new();

    // Add node name
    obj.insert(
        "name".to_string(),
        JsonValue::String(node.name().value().to_string()),
    );

    // Add arguments
    let mut args = Vec::new();
    for entry in node.entries() {
        if entry.name().is_none() {
            args.push(kdl_value_to_json(entry.value())?);
        }
    }
    if !args.is_empty() {
        obj.insert("args".to_string(), JsonValue::Array(args));
    }

    // Add properties
    let mut props = Map::new();
    for entry in node.entries() {
        if let Some(name) = entry.name() {
            props.insert(name.value().to_string(), kdl_value_to_json(entry.value())?);
        }
    }
    if !props.is_empty() {
        obj.insert("properties".to_string(), JsonValue::Object(props));
    }

    // Add children
    if let Some(children) = node.children() {
        let child_nodes: Vec<JsonValue> = children
            .nodes()
            .iter()
            .map(node_to_json)
            .collect::<Result<Vec<_>>>()?;
        if !child_nodes.is_empty() {
            obj.insert("children".to_string(), JsonValue::Array(child_nodes));
        }
    }

    Ok(JsonValue::Object(obj))
}

fn kdl_value_to_json(value: &KdlValue) -> Result<JsonValue> {
    let json_value = match value {
        KdlValue::String(s) => JsonValue::String(s.clone()),
        KdlValue::Bool(b) => JsonValue::Bool(*b),
        KdlValue::Null => JsonValue::Null,
        other => {
            // Try to parse as number first
            let s = other.to_string();
            if let Ok(i) = s.parse::<i64>() {
                JsonValue::Number(serde_json::Number::from(i))
            } else if let Ok(f) = s.parse::<f64>() {
                if let Some(num) = serde_json::Number::from_f64(f) {
                    JsonValue::Number(num)
                } else {
                    JsonValue::String(s)
                }
            } else {
                JsonValue::String(s)
            }
        }
    };
    Ok(json_value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format_to_string<F: Formatter>(result: &QueryResult) -> String {
        let mut buffer = Vec::new();
        let writer = OutputWriter::new(&mut buffer);
        F::format(result, writer).unwrap();
        String::from_utf8(buffer).unwrap()
    }

    #[test]
    fn test_text_formatter_strings() {
        let result = QueryResult::Strings(vec!["hello".to_string(), "world".to_string()]);
        let output = format_to_string::<TextFormatter>(&result);
        assert_eq!(output, "hello\nworld\n");
    }

    #[test]
    fn test_text_formatter_empty() {
        let result = QueryResult::Empty;
        let output = format_to_string::<TextFormatter>(&result);
        assert_eq!(output, "");
    }

    #[test]
    fn test_json_formatter_strings() {
        let result = QueryResult::Strings(vec!["hello".to_string(), "world".to_string()]);
        let output = format_to_string::<JsonFormatter>(&result);

        let parsed: JsonValue = serde_json::from_str(&output).unwrap();
        match parsed {
            JsonValue::Array(arr) => {
                assert_eq!(arr.len(), 2);
                assert_eq!(arr[0], JsonValue::String("hello".to_string()));
                assert_eq!(arr[1], JsonValue::String("world".to_string()));
            }
            _ => panic!("Expected JSON array"),
        }
    }

    #[test]
    fn test_escape_string() {
        assert_eq!(escape_string("hello"), "hello");
        assert_eq!(escape_string("hello\"world"), "hello\\\"world");
        assert_eq!(escape_string("hello\nworld"), "hello\\nworld");
        assert_eq!(escape_string("hello\\world"), "hello\\\\world");
    }

    #[test]
    fn test_kdl_value_to_json() {
        assert_eq!(
            kdl_value_to_json(&KdlValue::String("test".to_string())).unwrap(),
            JsonValue::String("test".to_string())
        );
        assert_eq!(
            kdl_value_to_json(&KdlValue::Bool(true)).unwrap(),
            JsonValue::Bool(true)
        );
        assert_eq!(kdl_value_to_json(&KdlValue::Null).unwrap(), JsonValue::Null);
    }
}
