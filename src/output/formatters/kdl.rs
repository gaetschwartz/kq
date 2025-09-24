use crate::{
    Result,
    output::{Formatter, OutputWriter},
    query::QueryResult,
};
use kdl::{KdlDocument, KdlEntry, KdlNode, KdlValue};
use std::io::Write;

/// KDL format output using AST-based syntax highlighting
pub struct KdlFormatter;

impl Formatter for KdlFormatter {
    fn format<W: Write>(result: QueryResult, mut writer: OutputWriter<W>) -> Result<()> {
        if result.is_empty() {
            // Output nothing for empty results
            return Ok(());
        }

        if writer.has_highlighting() {
            // Use AST-based highlighting when highlighting is enabled
            write_highlighted_document(result.document(), &mut writer)?;
        } else {
            // Fallback to basic string output for non-highlighted output
            writer.write_str(&result.to_string())?;
        }

        Ok(())
    }
}

/// Write a KdlDocument with syntax highlighting using AST traversal
fn write_highlighted_document<W: Write>(
    document: &KdlDocument,
    writer: &mut OutputWriter<W>,
) -> Result<()> {
    let nodes = document.nodes();

    for (i, node) in nodes.iter().enumerate() {
        write_highlighted_node(node, writer, 0)?;

        // Add newline between nodes, but not after the last one
        if i < nodes.len() - 1 {
            writer.write_str("\n")?;
        }
    }

    Ok(())
}

/// Write a KdlNode with syntax highlighting
fn write_highlighted_node<W: Write>(
    node: &KdlNode,
    writer: &mut OutputWriter<W>,
    indent_level: usize,
) -> Result<()> {
    // Write indentation
    for _ in 0..indent_level {
        writer.write_str("  ")?;
    }

    // Write node type if present
    if let Some(ty) = node.ty() {
        writer.write_operator("(")?;
        writer.write_node_name(ty.value())?;
        writer.write_operator(")")?;
    }

    // Write node name with highlighting
    writer.write_node_name(node.name().value())?;

    // Write entries (arguments and properties)
    for entry in node.entries() {
        writer.write_str(" ")?;
        write_highlighted_entry(entry, writer)?;
    }

    // Write children if present
    if let Some(children) = node.children() {
        writer.write_str(" ")?;
        writer.write_bracket("{")?;

        let child_nodes = children.nodes();
        if !child_nodes.is_empty() {
            writer.write_str("\n")?;
            for (i, child) in child_nodes.iter().enumerate() {
                write_highlighted_node(child, writer, indent_level + 1)?;
                if i < child_nodes.len() - 1 {
                    writer.write_str("\n")?;
                }
            }
            writer.write_str("\n")?;
            // Write closing brace indentation
            for _ in 0..indent_level {
                writer.write_str("  ")?;
            }
        }
        writer.write_bracket("}")?;
    }

    Ok(())
}

/// Write a KdlEntry (argument or property) with syntax highlighting
fn write_highlighted_entry<W: Write>(entry: &KdlEntry, writer: &mut OutputWriter<W>) -> Result<()> {
    // Write entry type if present
    if let Some(ty) = entry.ty() {
        writer.write_operator("(")?;
        writer.write_node_name(ty.value())?;
        writer.write_operator(")")?;
    }

    // Write property key if this is a property (has a name)
    if let Some(name) = entry.name() {
        writer.write_property_key(name.value())?;
        writer.write_operator("=")?;
    }

    // Write the value with appropriate highlighting
    write_highlighted_value(entry.value(), writer)?;

    Ok(())
}

/// Write a KdlValue with syntax highlighting based on its type
fn write_highlighted_value<W: Write>(value: &KdlValue, writer: &mut OutputWriter<W>) -> Result<()> {
    match value {
        KdlValue::String(s) => {
            // Write string with quotes and proper escaping
            writer.write_string_literal(&format!("\"{}\"", escape_kdl_string(s)))?;
        }
        KdlValue::Bool(b) => {
            writer.write_boolean_literal(&b.to_string())?;
        }
        KdlValue::Null => {
            writer.write_null_literal()?;
        }
        // Handle numeric types by checking the string representation
        other => {
            let value_str = other.to_string();
            // Try to determine if it's a number by parsing
            if value_str.parse::<i64>().is_ok() || value_str.parse::<f64>().is_ok() {
                writer.write_number_literal(&value_str)?;
            } else {
                // Fallback to property value highlighting for other types
                writer.write_property_value(&value_str)?;
            }
        }
    }

    Ok(())
}

/// Escape special characters in KDL strings
fn escape_kdl_string(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '"' => "\\\"".to_string(),
            '\\' => "\\\\".to_string(),
            '\n' => "\\n".to_string(),
            '\r' => "\\r".to_string(),
            '\t' => "\\t".to_string(),
            other => other.to_string(),
        })
        .collect()
}
