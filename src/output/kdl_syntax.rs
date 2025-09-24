/// Specialized KDL syntax highlighting
use crate::output::{OutputWriter, Result};
use kdl::{KdlDocument, KdlNode, KdlValue};
use std::io::Write;

/// KDL-specific syntax highlighting functionality
pub struct KdlSyntaxWriter;

impl KdlSyntaxWriter {
    /// Write a KDL document with full syntax highlighting
    pub fn write_document<W: Write>(doc: &KdlDocument, writer: &mut OutputWriter<W>) -> Result<()> {
        for (i, node) in doc.nodes().iter().enumerate() {
            if i > 0 {
                writer.write_str("\n")?;
            }
            Self::write_node(node, writer, 0)?;
        }
        Ok(())
    }

    /// Write a single KDL node with syntax highlighting
    pub fn write_node<W: Write>(
        node: &KdlNode,
        writer: &mut OutputWriter<W>,
        indent_level: usize,
    ) -> Result<()> {
        // Write indentation
        for _ in 0..indent_level {
            writer.write_str("    ")?; // 4 spaces for KDL indentation
        }

        // Write node name with highlighting
        writer.write_node_name(node.name().value())?;

        // Write entries (arguments and properties)
        for entry in node.entries() {
            writer.write_str(" ")?;

            if let Some(name) = entry.name() {
                // Property: key=value
                writer.write_property_key(name.value())?;
                writer.write_operator("=")?;
                Self::write_value(entry.value(), writer)?;
            } else {
                // Argument: just the value
                Self::write_value(entry.value(), writer)?;
            }
        }

        // Write children block if present
        if let Some(children) = node.children() {
            if !children.nodes().is_empty() {
                writer.write_str(" ")?;
                writer.write_bracket("{")?;
                writer.write_str("\n")?;

                for (i, child) in children.nodes().iter().enumerate() {
                    if i > 0 {
                        writer.write_str("\n")?;
                    }
                    Self::write_node(child, writer, indent_level + 1)?;
                }

                writer.write_str("\n")?;
                for _ in 0..indent_level {
                    writer.write_str("    ")?;
                }
                writer.write_bracket("}")?;
            }
        }

        Ok(())
    }

    /// Write a KDL value with appropriate syntax highlighting
    fn write_value<W: Write>(value: &KdlValue, writer: &mut OutputWriter<W>) -> Result<()> {
        match value {
            KdlValue::String(s) => {
                let formatted = format!("\"{}\"", escape_kdl_string(s));
                writer.write_string_literal(&formatted)?;
            }
            KdlValue::Bool(b) => {
                let formatted = if *b { "#true" } else { "#false" };
                writer.write_boolean_literal(formatted)?;
            }
            KdlValue::Null => {
                writer.write_null_literal()?;
            }
            other => {
                // Numbers and other types
                let s = other.to_string();
                if s.chars().all(|c| {
                    c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'
                }) {
                    writer.write_number_literal(&s)?;
                } else {
                    writer.write_str(&s)?;
                }
            }
        }
        Ok(())
    }

    /// Write multiple nodes as a simple list (for query results)
    pub fn write_nodes<W: Write>(nodes: &[KdlNode], writer: &mut OutputWriter<W>) -> Result<()> {
        for (i, node) in nodes.iter().enumerate() {
            if i > 0 {
                writer.write_str("\n")?;
            }
            Self::write_node(node, writer, 0)?;
        }
        if !nodes.is_empty() {
            writer.write_str("\n")?;
        }
        Ok(())
    }

    /// Write KDL values as a simple list
    pub fn write_values<W: Write>(values: &[KdlValue], writer: &mut OutputWriter<W>) -> Result<()> {
        for (i, value) in values.iter().enumerate() {
            if i > 0 {
                writer.write_str("\n")?;
            }
            Self::write_value(value, writer)?;
        }
        if !values.is_empty() {
            writer.write_str("\n")?;
        }
        Ok(())
    }

    /// Pretty print a single value with context
    pub fn write_value_pretty<W: Write>(
        value: &KdlValue,
        writer: &mut OutputWriter<W>,
        index: usize,
    ) -> Result<()> {
        writer.write_str(&format!("  {}: ", index + 1))?;
        Self::write_value(value, writer)?;
        writer.write_str("\n")?;
        Ok(())
    }

    /// Pretty print nodes with numbering
    pub fn write_nodes_pretty<W: Write>(
        nodes: &[KdlNode],
        writer: &mut OutputWriter<W>,
    ) -> Result<()> {
        if nodes.is_empty() {
            writer.write_str("(no nodes found)\n")?;
        } else {
            writer.write_str(&format!("Found {} node(s):\n", nodes.len()))?;
            for (i, node) in nodes.iter().enumerate() {
                writer.write_str(&format!("  {}: ", i + 1))?;
                writer.write_node_name(node.name().value())?;
                writer.write_str("\n")?;
            }
        }
        Ok(())
    }

    /// Pretty print values with numbering
    pub fn write_values_pretty<W: Write>(
        values: &[KdlValue],
        writer: &mut OutputWriter<W>,
    ) -> Result<()> {
        if values.is_empty() {
            writer.write_str("(no values found)\n")?;
        } else {
            writer.write_str(&format!("Found {} value(s):\n", values.len()))?;
            for (i, value) in values.iter().enumerate() {
                Self::write_value_pretty(value, writer, i)?;
            }
        }
        Ok(())
    }
}

/// Escape special characters in KDL strings
fn escape_kdl_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::{OutputWriter, Theme};
    use kdl::KdlDocument;

    #[test]
    fn test_write_simple_node() {
        let kdl: KdlDocument = r#"node "value""#.parse().unwrap();
        let node = &kdl.nodes()[0];

        let mut buffer = Vec::new();
        let mut writer = OutputWriter::with_highlighting(&mut buffer, Theme::Dark);

        KdlSyntaxWriter::write_node(node, &mut writer, 0).unwrap();

        let output = String::from_utf8(buffer).unwrap();
        // Should contain ANSI codes for highlighting
        assert!(output.contains("node"));
        assert!(output.contains("\"value\""));
    }

    #[test]
    fn test_write_node_with_properties() {
        let kdl: KdlDocument = r#"node key="value" number=42"#.parse().unwrap();
        let node = &kdl.nodes()[0];

        let mut buffer = Vec::new();
        let mut writer = OutputWriter::with_highlighting(&mut buffer, Theme::Dark);

        KdlSyntaxWriter::write_node(node, &mut writer, 0).unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains("node"));
        assert!(output.contains("key"));
        assert!(output.contains("value"));
        assert!(output.contains("42"));
    }

    #[test]
    fn test_write_nested_nodes() {
        let kdl: KdlDocument = r#"
            parent {
                child "nested"
            }
        "#
        .parse()
        .unwrap();

        let mut buffer = Vec::new();
        let mut writer = OutputWriter::with_highlighting(&mut buffer, Theme::Dark);

        KdlSyntaxWriter::write_document(&kdl, &mut writer).unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains("parent"));
        assert!(output.contains("child"));
        assert!(output.contains("nested"));
        assert!(output.contains("{"));
        assert!(output.contains("}"));
    }

    #[test]
    fn test_write_values_pretty() {
        let values = vec![
            KdlValue::String("test".to_string()),
            KdlValue::Bool(true),
            KdlValue::Null,
        ];

        let mut buffer = Vec::new();
        let mut writer = OutputWriter::with_highlighting(&mut buffer, Theme::Dark);

        KdlSyntaxWriter::write_values_pretty(&values, &mut writer).unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains("Found 3 value(s)"));
        assert!(output.contains("1: "));
        assert!(output.contains("2: "));
        assert!(output.contains("3: "));
    }

    #[test]
    fn test_escape_kdl_string() {
        assert_eq!(escape_kdl_string("hello"), "hello");
        assert_eq!(escape_kdl_string("hello\"world"), "hello\\\"world");
        assert_eq!(escape_kdl_string("hello\nworld"), "hello\\nworld");
        assert_eq!(escape_kdl_string("hello\\world"), "hello\\\\world");
    }
}
