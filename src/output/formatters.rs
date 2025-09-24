use crate::error::{KqError, Result};
use crate::output::OutputWriter;
use crate::query::QueryResult;
use kdl::{KdlNode, KdlValue};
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
        if result.is_empty() {
            // Output nothing for empty results
            return Ok(());
        }

        // Use the document's string representation to preserve comments
        let text = result.document().to_string();

        if writer.has_highlighting() {
            // Use text-based syntax highlighting that preserves comments
            crate::output::KdlSyntaxWriter::write_text_with_highlighting(&text, &mut writer)?;
        } else {
            // Plain KDL output
            writer.write_str(&text)?;
        }

        Ok(())
    }
}

/// JSON format output
pub struct JsonFormatter;

impl Formatter for JsonFormatter {
    fn format<W: Write>(result: &QueryResult, mut writer: OutputWriter<W>) -> Result<()> {
        let json_nodes: Vec<JsonValue> = result
            .nodes()
            .iter()
            .map(node_to_json)
            .collect::<Result<Vec<_>>>()?;
        let json_value = JsonValue::Array(json_nodes);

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
        let json_nodes: Vec<JsonValue> = result
            .nodes()
            .iter()
            .map(node_to_json)
            .collect::<Result<Vec<_>>>()?;
        let json_value = JsonValue::Array(json_nodes);

        let yaml_str = serde_yaml::to_string(&json_value).map_err(KqError::output_error)?;
        writer.write_str(&yaml_str)?;
        Ok(())
    }
}


// Helper functions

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
    fn test_json_formatter_strings() {
        let result = QueryResult::from_strings(vec!["hello".to_string(), "world".to_string()]);
        let output = format_to_string::<JsonFormatter>(&result);

        let parsed: JsonValue = serde_json::from_str(&output).unwrap();
        match parsed {
            JsonValue::Array(arr) => {
                assert_eq!(arr.len(), 2);
                // The synthetic nodes will have "args" arrays with the string values
                if let Some(node_obj) = arr[0].as_object() {
                    if let Some(args_arr) = node_obj.get("args").and_then(|v| v.as_array()) {
                        assert_eq!(args_arr[0], JsonValue::String("hello".to_string()));
                    }
                }
                if let Some(node_obj) = arr[1].as_object() {
                    if let Some(args_arr) = node_obj.get("args").and_then(|v| v.as_array()) {
                        assert_eq!(args_arr[0], JsonValue::String("world".to_string()));
                    }
                }
            }
            _ => panic!("Expected JSON array"),
        }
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
