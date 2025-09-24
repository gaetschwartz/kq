use crate::error::{KqError, Result};
use crate::output::highlighting::{SyntaxHighlighter, Theme};
use std::io::Write;

/// Output writer wrapper that provides additional functionality
pub struct OutputWriter<W: Write> {
    writer: W,
    indent_level: usize,
    indent_string: String,
    syntax_highlighting: Option<SyntaxHighlighter>,
}

impl<W: Write> OutputWriter<W> {
    /// Create a new output writer
    pub fn new(writer: W) -> Self {
        Self {
            writer,
            indent_level: 0,
            indent_string: "  ".to_string(), // 2 spaces by default
            syntax_highlighting: None,
        }
    }

    /// Create a new output writer with syntax highlighting
    pub fn with_highlighting(writer: W, theme: Theme) -> Self {
        Self {
            writer,
            indent_level: 0,
            indent_string: "  ".to_string(),
            syntax_highlighting: Some(SyntaxHighlighter::new(theme)),
        }
    }

    /// Enable syntax highlighting with the specified theme
    pub fn enable_highlighting(&mut self, theme: Theme) {
        self.syntax_highlighting = Some(SyntaxHighlighter::new(theme));
    }

    /// Disable syntax highlighting
    pub fn disable_highlighting(&mut self) {
        self.syntax_highlighting = None;
    }

    /// Check if syntax highlighting is enabled
    pub fn has_highlighting(&self) -> bool {
        self.syntax_highlighting.is_some()
    }

    /// Set the indentation string (e.g., "  " for 2 spaces, "\t" for tabs)
    pub fn set_indent(&mut self, indent: String) {
        self.indent_string = indent;
    }

    /// Increase indentation level
    pub fn indent(&mut self) {
        self.indent_level += 1;
    }

    /// Decrease indentation level
    pub fn dedent(&mut self) {
        if self.indent_level > 0 {
            self.indent_level -= 1;
        }
    }

    /// Write a string without any modification
    pub fn write_str(&mut self, s: &str) -> Result<()> {
        self.writer
            .write_all(s.as_bytes())
            .map_err(KqError::output_error)?;
        Ok(())
    }

    /// Write a string with automatic syntax highlighting
    pub fn write_highlighted(&mut self, text: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.auto_highlight(text);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(text)
        }
    }

    /// Write a node name with highlighting
    pub fn write_node_name(&mut self, name: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_node_name(name);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(name)
        }
    }

    /// Write a property key with highlighting
    pub fn write_property_key(&mut self, key: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_property_key(key);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(key)
        }
    }

    /// Write a property value with highlighting
    pub fn write_property_value(&mut self, value: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_property_value(value);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(value)
        }
    }

    /// Write a string literal with highlighting
    pub fn write_string_literal(&mut self, s: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_string(s);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(s)
        }
    }

    /// Write a number literal with highlighting
    pub fn write_number_literal(&mut self, n: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_number(n);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(n)
        }
    }

    /// Write a boolean literal with highlighting
    pub fn write_boolean_literal(&mut self, b: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_boolean(b);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(b)
        }
    }

    /// Write a null literal with highlighting
    pub fn write_null_literal(&mut self) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_null("null");
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str("null")
        }
    }

    /// Write a comment with highlighting
    pub fn write_comment(&mut self, comment: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_comment(comment);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(comment)
        }
    }

    /// Write an operator or bracket with highlighting
    pub fn write_operator(&mut self, op: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_operator(op);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(op)
        }
    }

    /// Write a bracket with highlighting
    pub fn write_bracket(&mut self, bracket: &str) -> Result<()> {
        if let Some(ref highlighter) = self.syntax_highlighting {
            let highlighted = highlighter.highlight_bracket(bracket);
            self.write_str(&format!("{}", highlighted))
        } else {
            self.write_str(bracket)
        }
    }

    /// Write a line with current indentation
    pub fn write_line(&mut self, s: &str) -> Result<()> {
        self.write_indent()?;
        self.write_str(s)?;
        self.write_str("\n")?;
        Ok(())
    }

    /// Write current indentation
    pub fn write_indent(&mut self) -> Result<()> {
        let indent_string = self.indent_string.clone();
        for _ in 0..self.indent_level {
            self.write_str(&indent_string)?;
        }
        Ok(())
    }

    /// Write a formatted string
    pub fn write_fmt(&mut self, args: std::fmt::Arguments) -> Result<()> {
        self.writer.write_fmt(args).map_err(KqError::output_error)?;
        Ok(())
    }

    /// Write multiple lines with proper indentation
    pub fn write_lines(&mut self, lines: &[&str]) -> Result<()> {
        for line in lines {
            self.write_line(line)?;
        }
        Ok(())
    }

    /// Write a block with increased indentation
    pub fn write_block<F>(&mut self, f: F) -> Result<()>
    where
        F: FnOnce(&mut Self) -> Result<()>,
    {
        self.indent();
        let result = f(self);
        self.dedent();
        result
    }

    /// Flush the underlying writer
    pub fn flush(&mut self) -> Result<()> {
        self.writer.flush().map_err(KqError::output_error)?;
        Ok(())
    }

    /// Get the current indentation level
    pub fn indent_level(&self) -> usize {
        self.indent_level
    }

    /// Reset indentation to zero
    pub fn reset_indent(&mut self) {
        self.indent_level = 0;
    }

    /// Get a reference to the underlying writer
    pub fn inner(&self) -> &W {
        &self.writer
    }

    /// Get a mutable reference to the underlying writer
    pub fn inner_mut(&mut self) -> &mut W {
        &mut self.writer
    }

    /// Consume the writer and return the underlying writer
    pub fn into_inner(self) -> W {
        self.writer
    }
}

impl<W: Write> Write for OutputWriter<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.writer.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.writer.flush()
    }
}

/// Helper for writing formatted output with proper error handling
pub struct FormattedWriter<W: Write> {
    writer: OutputWriter<W>,
}

impl<W: Write> FormattedWriter<W> {
    pub fn new(writer: W) -> Self {
        Self {
            writer: OutputWriter::new(writer),
        }
    }

    /// Write a key-value pair
    pub fn write_key_value(&mut self, key: &str, value: &str) -> Result<()> {
        self.writer.write_fmt(format_args!("{}: {}\n", key, value))
    }

    /// Write a section header
    pub fn write_section(&mut self, title: &str) -> Result<()> {
        self.writer.write_str("\n")?;
        self.writer.write_line(&format!("=== {} ===", title))?;
        Ok(())
    }

    /// Write a list of items
    pub fn write_list(&mut self, items: &[&str]) -> Result<()> {
        for item in items {
            self.writer.write_line(&format!("- {}", item))?;
        }
        Ok(())
    }

    /// Write an object/map structure
    pub fn write_object<F>(&mut self, name: &str, f: F) -> Result<()>
    where
        F: FnOnce(&mut OutputWriter<&mut Vec<u8>>) -> Result<()>,
    {
        self.writer.write_line(&format!("{}:", name))?;
        self.writer.write_block(|w| {
            let mut inner_writer = Vec::new();
            {
                let mut inner_output_writer = OutputWriter::new(&mut inner_writer);
                f(&mut inner_output_writer)?;
            }
            w.write_str(&String::from_utf8_lossy(&inner_writer))?;
            Ok(())
        })?;
        Ok(())
    }

    /// Get the underlying output writer
    pub fn writer(&mut self) -> &mut OutputWriter<W> {
        &mut self.writer
    }

    /// Finish writing and return the underlying writer
    pub fn finish(self) -> W {
        self.writer.into_inner()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_writer_basic() {
        let mut buffer = Vec::new();
        let mut writer = OutputWriter::new(&mut buffer);

        writer.write_str("hello").unwrap();
        writer.write_str(" world").unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert_eq!(output, "hello world");
    }

    #[test]
    fn test_output_writer_lines() {
        let mut buffer = Vec::new();
        let mut writer = OutputWriter::new(&mut buffer);

        writer.write_line("line 1").unwrap();
        writer.write_line("line 2").unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert_eq!(output, "line 1\nline 2\n");
    }

    #[test]
    fn test_output_writer_indentation() {
        let mut buffer = Vec::new();
        let mut writer = OutputWriter::new(&mut buffer);

        writer.write_line("level 0").unwrap();
        writer.indent();
        writer.write_line("level 1").unwrap();
        writer.indent();
        writer.write_line("level 2").unwrap();
        writer.dedent();
        writer.write_line("level 1 again").unwrap();
        writer.dedent();
        writer.write_line("level 0 again").unwrap();

        let output = String::from_utf8(buffer).unwrap();
        let expected = "level 0\n  level 1\n    level 2\n  level 1 again\nlevel 0 again\n";
        assert_eq!(output, expected);
    }

    #[test]
    fn test_output_writer_block() {
        let mut buffer = Vec::new();
        let mut writer = OutputWriter::new(&mut buffer);

        writer.write_line("before block").unwrap();
        writer
            .write_block(|w| {
                w.write_line("inside block").unwrap();
                w.write_block(|w2| {
                    w2.write_line("nested block").unwrap();
                    Ok(())
                })?;
                Ok(())
            })
            .unwrap();
        writer.write_line("after block").unwrap();

        let output = String::from_utf8(buffer).unwrap();
        let expected = "before block\n  inside block\n    nested block\nafter block\n";
        assert_eq!(output, expected);
    }

    #[test]
    fn test_output_writer_custom_indent() {
        let mut buffer = Vec::new();
        let mut writer = OutputWriter::new(&mut buffer);
        writer.set_indent("\t".to_string());

        writer.write_line("level 0").unwrap();
        writer.indent();
        writer.write_line("level 1").unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert_eq!(output, "level 0\n\tlevel 1\n");
    }

    #[test]
    fn test_formatted_writer_key_value() {
        let mut buffer = Vec::new();
        let mut writer = FormattedWriter::new(&mut buffer);

        writer.write_key_value("name", "test").unwrap();
        writer.write_key_value("value", "42").unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert_eq!(output, "name: test\nvalue: 42\n");
    }

    #[test]
    fn test_formatted_writer_list() {
        let mut buffer = Vec::new();
        let mut writer = FormattedWriter::new(&mut buffer);

        writer.write_list(&["item1", "item2", "item3"]).unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert_eq!(output, "- item1\n- item2\n- item3\n");
    }

    #[test]
    fn test_formatted_writer_section() {
        let mut buffer = Vec::new();
        let mut writer = FormattedWriter::new(&mut buffer);

        writer.write_section("Test Section").unwrap();

        let output = String::from_utf8(buffer).unwrap();
        assert_eq!(output, "\n=== Test Section ===\n");
    }

    #[test]
    fn test_indent_level_operations() {
        let mut buffer = Vec::new();
        let mut writer = OutputWriter::new(&mut buffer);

        assert_eq!(writer.indent_level(), 0);

        writer.indent();
        assert_eq!(writer.indent_level(), 1);

        writer.indent();
        assert_eq!(writer.indent_level(), 2);

        writer.dedent();
        assert_eq!(writer.indent_level(), 1);

        writer.reset_indent();
        assert_eq!(writer.indent_level(), 0);

        // Test that dedent doesn't go below 0
        writer.dedent();
        assert_eq!(writer.indent_level(), 0);
    }
}
