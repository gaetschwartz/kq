/// ANSI color codes and styling for syntax highlighting
use std::fmt;

/// Theme for syntax highlighting
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Theme {
    /// Dark theme with bright colors
    Dark,
    /// Light theme with darker colors
    Light,
    /// High contrast theme
    HighContrast,
    /// Catppuccin Latte (light theme)
    CatppuccinLatte,
    /// Catppuccin Frappé (medium dark theme)
    CatppuccinFrappe,
    /// Catppuccin Macchiato (dark theme)
    CatppuccinMacchiato,
    /// Catppuccin Mocha (darkest theme)
    #[default]
    CatppuccinMocha,
}

/// Catppuccin color constants
#[allow(dead_code)]
mod catppuccin {
    /// Catppuccin Latte colors (light theme)
    pub mod latte {
        pub const TEXT: &str = "\x1b[38;2;76;79;105m"; // #4c4f69
        pub const SUBTEXT0: &str = "\x1b[38;2;108;111;133m"; // #6c6f85
        pub const SUBTEXT1: &str = "\x1b[38;2;92;95;119m"; // #5c5f77
        pub const OVERLAY2: &str = "\x1b[38;2;156;160;176m"; // #9ca0b0
        pub const BLUE: &str = "\x1b[38;2;30;102;245m"; // #1e66f5
        pub const GREEN: &str = "\x1b[38;2;64;160;43m"; // #40a02b
        pub const YELLOW: &str = "\x1b[38;2;223;142;29m"; // #df8e1d
        pub const RED: &str = "\x1b[38;2;210;15;57m"; // #d20f39
        pub const MAUVE: &str = "\x1b[38;2;136;57;239m"; // #8839ef
        pub const PEACH: &str = "\x1b[38;2;254;100;11m"; // #fe640b
        pub const SKY: &str = "\x1b[38;2;4;165;229m"; // #04a5e5
    }

    /// Catppuccin Frappé colors (medium dark theme)
    pub mod frappe {
        pub const TEXT: &str = "\x1b[38;2;198;208;245m"; // #c6d0f5
        pub const SUBTEXT0: &str = "\x1b[38;2;165;173;206m"; // #a5adce
        pub const SUBTEXT1: &str = "\x1b[38;2;181;191;226m"; // #b5bfe2
        pub const OVERLAY2: &str = "\x1b[38;2;115;121;148m"; // #737994
        pub const BLUE: &str = "\x1b[38;2;140;170;238m"; // #8caaee
        pub const GREEN: &str = "\x1b[38;2;166;227;161m"; // #a6e3a1
        pub const YELLOW: &str = "\x1b[38;2;229;200;144m"; // #e5c890
        pub const RED: &str = "\x1b[38;2;231;130;132m"; // #e78284
        pub const MAUVE: &str = "\x1b[38;2;202;158;230m"; // #ca9ee6
        pub const PEACH: &str = "\x1b[38;2;239;159;118m"; // #ef9f76
        pub const SKY: &str = "\x1b[38;2;153;209;219m"; // #99d1db
    }

    /// Catppuccin Macchiato colors (dark theme)
    pub mod macchiato {
        pub const TEXT: &str = "\x1b[38;2;202;211;245m"; // #cad3f5
        pub const SUBTEXT0: &str = "\x1b[38;2;165;173;203m"; // #a5adcb
        pub const SUBTEXT1: &str = "\x1b[38;2;184;192;224m"; // #b8c0e0
        pub const OVERLAY2: &str = "\x1b[38;2;110;115;141m"; // #6e738d
        pub const BLUE: &str = "\x1b[38;2;138;173;244m"; // #8aadf4
        pub const GREEN: &str = "\x1b[38;2;166;218;149m"; // #a6da95
        pub const YELLOW: &str = "\x1b[38;2;238;212;159m"; // #eed49f
        pub const RED: &str = "\x1b[38;2;237;135;150m"; // #ed8796
        pub const MAUVE: &str = "\x1b[38;2;198;160;246m"; // #c6a0f6
        pub const PEACH: &str = "\x1b[38;2;245;169;127m"; // #f5a97f
        pub const SKY: &str = "\x1b[38;2;145;215;227m"; // #91d7e3
    }

    /// Catppuccin Mocha colors (darkest theme)
    pub mod mocha {
        pub const TEXT: &str = "\x1b[38;2;205;214;244m"; // #cdd6f4
        pub const SUBTEXT0: &str = "\x1b[38;2;166;173;200m"; // #a6adc8
        pub const SUBTEXT1: &str = "\x1b[38;2;186;194;222m"; // #bac2de
        pub const OVERLAY2: &str = "\x1b[38;2;108;112;134m"; // #6c7086
        pub const BLUE: &str = "\x1b[38;2;137;180;250m"; // #89b4fa
        pub const GREEN: &str = "\x1b[38;2;166;227;161m"; // #a6e3a1
        pub const YELLOW: &str = "\x1b[38;2;249;226;175m"; // #f9e2af
        pub const RED: &str = "\x1b[38;2;243;139;168m"; // #f38ba8
        pub const MAUVE: &str = "\x1b[38;2;203;166;247m"; // #cba6f7
        pub const PEACH: &str = "\x1b[38;2;250;179;135m"; // #fab387
        pub const SKY: &str = "\x1b[38;2;137;220;235m"; // #89dceb
    }
}

/// ANSI color codes for different syntax elements
#[derive(Debug, Clone)]
pub struct ColorScheme {
    pub node_name: &'static str,
    pub property_key: &'static str,
    pub property_value: &'static str,
    pub string_literal: &'static str,
    pub number_literal: &'static str,
    pub boolean_literal: &'static str,
    pub null_literal: &'static str,
    pub comment: &'static str,
    pub operator: &'static str,
    pub bracket: &'static str,
    pub reset: &'static str,
}

impl Theme {
    pub fn color_scheme(self) -> ColorScheme {
        match self {
            Theme::Dark => ColorScheme {
                node_name: "\x1b[1;36m",     // Bright cyan, bold
                property_key: "\x1b[1;33m",  // Bright yellow, bold
                property_value: "\x1b[32m",  // Green
                string_literal: "\x1b[92m",  // Bright green
                number_literal: "\x1b[94m",  // Bright blue
                boolean_literal: "\x1b[95m", // Bright magenta
                null_literal: "\x1b[90m",    // Dark gray
                comment: "\x1b[2;37m",       // Dim white
                operator: "\x1b[1;37m",      // Bright white, bold
                bracket: "\x1b[1;37m",       // Bright white, bold
                reset: "\x1b[0m",            // Reset
            },
            Theme::Light => ColorScheme {
                node_name: "\x1b[1;34m",     // Blue, bold
                property_key: "\x1b[1;31m",  // Red, bold
                property_value: "\x1b[35m",  // Magenta
                string_literal: "\x1b[32m",  // Green
                number_literal: "\x1b[34m",  // Blue
                boolean_literal: "\x1b[35m", // Magenta
                null_literal: "\x1b[90m",    // Dark gray
                comment: "\x1b[2;90m",       // Dim gray
                operator: "\x1b[30m",        // Black
                bracket: "\x1b[30m",         // Black
                reset: "\x1b[0m",            // Reset
            },
            Theme::HighContrast => ColorScheme {
                node_name: "\x1b[1;97;44m",       // Bright white on blue background, bold
                property_key: "\x1b[1;97;41m",    // Bright white on red background, bold
                property_value: "\x1b[1;30;47m",  // Black on white background, bold
                string_literal: "\x1b[1;97;42m",  // Bright white on green background, bold
                number_literal: "\x1b[1;97;44m",  // Bright white on blue background, bold
                boolean_literal: "\x1b[1;97;45m", // Bright white on magenta background, bold
                null_literal: "\x1b[1;37;40m",    // White on black background, bold
                comment: "\x1b[2;37m",            // Dim white
                operator: "\x1b[1;97m",           // Bright white, bold
                bracket: "\x1b[1;97m",            // Bright white, bold
                reset: "\x1b[0m",                 // Reset
            },
            // Catppuccin Latte (light theme) - Following style guide semantic mapping
            Theme::CatppuccinLatte => ColorScheme {
                node_name: catppuccin::latte::BLUE,        // Keywords: Blue
                property_key: catppuccin::latte::MAUVE, // Methods/Functions: Mauve (like function names)
                property_value: catppuccin::latte::TEXT, // Body text for values
                string_literal: catppuccin::latte::GREEN, // Strings: Green
                number_literal: catppuccin::latte::PEACH, // Constants/Numbers: Peach
                boolean_literal: catppuccin::latte::MAUVE, // Keywords-like: Mauve
                null_literal: catppuccin::latte::OVERLAY2, // Comments/Subtle: Overlay 2
                comment: catppuccin::latte::OVERLAY2,   // Comments: Overlay 2
                operator: catppuccin::latte::SKY,       // Operators: Sky
                bracket: catppuccin::latte::TEXT,       // General text
                reset: "\x1b[0m",
            },
            // Catppuccin Frappé (medium dark theme)
            Theme::CatppuccinFrappe => ColorScheme {
                node_name: catppuccin::frappe::BLUE,
                property_key: catppuccin::frappe::MAUVE,
                property_value: catppuccin::frappe::TEXT,
                string_literal: catppuccin::frappe::GREEN,
                number_literal: catppuccin::frappe::PEACH,
                boolean_literal: catppuccin::frappe::MAUVE,
                null_literal: catppuccin::frappe::OVERLAY2,
                comment: catppuccin::frappe::OVERLAY2,
                operator: catppuccin::frappe::SKY,
                bracket: catppuccin::frappe::TEXT,
                reset: "\x1b[0m",
            },
            // Catppuccin Macchiato (dark theme)
            Theme::CatppuccinMacchiato => ColorScheme {
                node_name: catppuccin::macchiato::BLUE,
                property_key: catppuccin::macchiato::MAUVE,
                property_value: catppuccin::macchiato::TEXT,
                string_literal: catppuccin::macchiato::GREEN,
                number_literal: catppuccin::macchiato::PEACH,
                boolean_literal: catppuccin::macchiato::MAUVE,
                null_literal: catppuccin::macchiato::OVERLAY2,
                comment: catppuccin::macchiato::OVERLAY2,
                operator: catppuccin::macchiato::SKY,
                bracket: catppuccin::macchiato::TEXT,
                reset: "\x1b[0m",
            },
            // Catppuccin Mocha (darkest theme) - Default
            Theme::CatppuccinMocha => ColorScheme {
                node_name: catppuccin::mocha::BLUE,
                property_key: catppuccin::mocha::MAUVE,
                property_value: catppuccin::mocha::TEXT,
                string_literal: catppuccin::mocha::GREEN,
                number_literal: catppuccin::mocha::PEACH,
                boolean_literal: catppuccin::mocha::MAUVE,
                null_literal: catppuccin::mocha::OVERLAY2,
                comment: catppuccin::mocha::OVERLAY2,
                operator: catppuccin::mocha::SKY,
                bracket: catppuccin::mocha::TEXT,
                reset: "\x1b[0m",
            },
        }
    }
}

/// Helper struct for writing colored text
pub struct ColoredText<'a> {
    pub text: &'a str,
    pub color: &'a str,
    pub reset: &'a str,
}

impl<'a> fmt::Display for ColoredText<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}{}", self.color, self.text, self.reset)
    }
}

/// Utilities for syntax highlighting
pub struct SyntaxHighlighter {
    scheme: ColorScheme,
}

impl SyntaxHighlighter {
    pub fn new(theme: Theme) -> Self {
        Self {
            scheme: theme.color_scheme(),
        }
    }

    /// Highlight a node name
    pub fn highlight_node_name<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.node_name,
            reset: self.scheme.reset,
        }
    }

    /// Highlight a property key
    pub fn highlight_property_key<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.property_key,
            reset: self.scheme.reset,
        }
    }

    /// Highlight a property value
    pub fn highlight_property_value<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.property_value,
            reset: self.scheme.reset,
        }
    }

    /// Highlight a string literal
    pub fn highlight_string<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.string_literal,
            reset: self.scheme.reset,
        }
    }

    /// Highlight a number literal
    pub fn highlight_number<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.number_literal,
            reset: self.scheme.reset,
        }
    }

    /// Highlight a boolean literal
    pub fn highlight_boolean<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.boolean_literal,
            reset: self.scheme.reset,
        }
    }

    /// Highlight a null literal
    pub fn highlight_null<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.null_literal,
            reset: self.scheme.reset,
        }
    }

    /// Highlight a comment
    pub fn highlight_comment<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.comment,
            reset: self.scheme.reset,
        }
    }

    /// Highlight an operator or bracket
    pub fn highlight_operator<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.operator,
            reset: self.scheme.reset,
        }
    }

    /// Highlight a bracket
    pub fn highlight_bracket<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        ColoredText {
            text,
            color: self.scheme.bracket,
            reset: self.scheme.reset,
        }
    }

    /// Auto-detect the appropriate highlighting based on content
    pub fn auto_highlight<'a>(&'a self, text: &'a str) -> ColoredText<'a> {
        // Simple heuristics for auto-highlighting
        if text.starts_with('"') && text.ends_with('"') {
            self.highlight_string(text)
        } else if text == "true" || text == "false" {
            self.highlight_boolean(text)
        } else if text == "null" {
            self.highlight_null(text)
        } else if text
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
        {
            self.highlight_number(text)
        } else if matches!(text, "{" | "}" | "[" | "]" | "(" | ")") {
            self.highlight_bracket(text)
        } else if matches!(text, "=" | ":" | ";" | ",") {
            self.highlight_operator(text)
        } else {
            // Default to no highlighting
            ColoredText {
                text,
                color: "",
                reset: "",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_color_schemes() {
        let dark = Theme::Dark.color_scheme();
        let light = Theme::Light.color_scheme();
        let high_contrast = Theme::HighContrast.color_scheme();

        // Ensure all themes have different color schemes
        assert_ne!(dark.node_name, light.node_name);
        assert_ne!(dark.node_name, high_contrast.node_name);
        assert_ne!(light.node_name, high_contrast.node_name);
    }

    #[test]
    fn test_syntax_highlighter_creation() {
        let highlighter = SyntaxHighlighter::new(Theme::Dark);
        let colored = highlighter.highlight_node_name("test");

        assert_eq!(colored.text, "test");
        assert_eq!(colored.color, "\x1b[1;36m");
        assert_eq!(colored.reset, "\x1b[0m");
    }

    #[test]
    fn test_auto_highlight() {
        let highlighter = SyntaxHighlighter::new(Theme::Dark);

        // Test string detection
        let string_colored = highlighter.auto_highlight("\"hello\"");
        assert_eq!(string_colored.color, highlighter.scheme.string_literal);

        // Test boolean detection
        let bool_colored = highlighter.auto_highlight("true");
        assert_eq!(bool_colored.color, highlighter.scheme.boolean_literal);

        // Test number detection
        let num_colored = highlighter.auto_highlight("123");
        assert_eq!(num_colored.color, highlighter.scheme.number_literal);

        // Test bracket detection
        let bracket_colored = highlighter.auto_highlight("{");
        assert_eq!(bracket_colored.color, highlighter.scheme.bracket);
    }

    #[test]
    fn test_colored_text_display() {
        let highlighter = SyntaxHighlighter::new(Theme::Dark);
        let colored = highlighter.highlight_node_name("test");
        let result = format!("{}", colored);

        assert_eq!(result, "\x1b[1;36mtest\x1b[0m");
    }
}
