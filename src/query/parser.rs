use super::ast::*;
use crate::error::{KqError, Result};

/// Parse a KQL query string into a Query AST
pub fn parse_query(input: &str) -> Result<Query> {
    let trimmed = input.trim();

    if trimmed.is_empty() {
        return Err(KqError::query_error(
            input,
            (0, input.len()).into(),
            "Empty query".to_string(),
        )
        .into());
    }

    let mut parser = Parser::new(trimmed);
    parser.parse_query()
}

/// KQL Parser implementation
struct Parser<'a> {
    input: &'a str,
    chars: Vec<char>,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input,
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    /// Parse the top-level query: selector (|| selector)*
    fn parse_query(&mut self) -> Result<Query> {
        let mut selectors = Vec::new();

        // Parse first selector
        selectors.push(self.parse_selector()?);

        // Parse additional selectors separated by ||
        while self.consume_optional_string("||") {
            self.skip_whitespace();
            selectors.push(self.parse_selector()?);
        }

        if !self.is_at_end() {
            return Err(self.error("Unexpected characters at end of query").into());
        }

        Ok(Query::new(selectors))
    }

    /// Parse a selector: filter (operator filter)*
    fn parse_selector(&mut self) -> Result<Selector> {
        self.skip_whitespace();

        // Parse initial filter
        let filter = self.parse_filter()?;
        let mut chain = Vec::new();

        // Parse chained selectors
        while let Some(operator) = self.try_parse_selector_operator()? {
            self.skip_whitespace();
            if self.is_at_end() {
                return Err(self.error(&format!("Expected filter after '{:?}' operator", operator)).into());
            }
            let next_filter = self.parse_selector_subsequent()?;
            chain.push((operator, next_filter));
        }

        Ok(Selector { filter, chain })
    }

    /// Parse a filter: top() or matchers
    fn parse_filter(&mut self) -> Result<Filter> {
        self.skip_whitespace();

        // Check for top()
        if self.peek_string("top(") {
            self.consume_string("top(")?;
            self.skip_whitespace();
            self.consume_char(')')?;
            return Ok(Filter::Top);
        }

        // Otherwise parse matchers
        let matchers = self.parse_matchers()?;
        Ok(Filter::Matchers(matchers))
    }

    /// Parse subsequent filter (used in chains)
    fn parse_selector_subsequent(&mut self) -> Result<Filter> {
        // Subsequent filters can't be top()
        self.skip_whitespace();
        let matchers = self.parse_matchers()?;
        Ok(Filter::Matchers(matchers))
    }

    /// Parse matchers: [type_matcher] [node_name] [accessor_matcher]*
    fn parse_matchers(&mut self) -> Result<Matchers> {
        let mut matchers = Matchers::new();

        self.skip_whitespace();

        // Try to parse type matcher first: () or (type)
        if self.peek_char('(') {
            matchers.type_matcher = Some(self.parse_type_matcher()?);
            self.skip_whitespace();
        }

        // Try to parse node name (string)
        if let Some(name) = self.try_parse_node_name()? {
            matchers.node_name = Some(name);
            self.skip_whitespace();
        }

        // Parse accessor matchers: [...]
        while self.peek_char('[') {
            matchers.accessor_matchers.push(self.parse_accessor_matcher()?);
            self.skip_whitespace();
        }

        Ok(matchers)
    }

    /// Parse type matcher: () or (type)
    fn parse_type_matcher(&mut self) -> Result<TypeMatcher> {
        self.consume_char('(')?;
        self.skip_whitespace();

        if self.peek_char(')') {
            self.consume_char(')')?;
            Ok(TypeMatcher::Any)
        } else {
            let type_name = self.parse_identifier()?;
            self.skip_whitespace();
            self.consume_char(')')?;
            Ok(TypeMatcher::Specific(type_name))
        }
    }

    /// Try to parse a node name (identifier)
    fn try_parse_node_name(&mut self) -> Result<Option<String>> {
        if self.is_at_identifier_start() {
            Ok(Some(self.parse_identifier()?))
        } else {
            Ok(None)
        }
    }

    /// Parse accessor matcher: [accessor] or [accessor op value]
    fn parse_accessor_matcher(&mut self) -> Result<AccessorMatcher> {
        self.consume_char('[')?;
        self.skip_whitespace();

        // Handle empty brackets [] - this represents matching all elements
        if self.peek_char(']') {
            self.consume_char(']')?;
            // Empty brackets should match all elements - we'll handle this by returning
            // a special accessor that the executor recognizes
            return Ok(AccessorMatcher::Simple(Accessor::Values)); // Use Values to represent "all"
        }

        // Parse accessor
        let accessor = self.parse_accessor()?;
        self.skip_whitespace();

        // Check for comparison operator
        if let Some(operator) = self.try_parse_matcher_operator()? {
            self.skip_whitespace();
            let value = self.parse_matcher_value()?;
            self.skip_whitespace();
            self.consume_char(']')?;
            Ok(AccessorMatcher::comparison(accessor, operator, value))
        } else {
            self.consume_char(']')?;
            Ok(AccessorMatcher::simple(accessor))
        }
    }

    /// Parse accessor: val(), prop(), name(), tag(), or identifier
    fn parse_accessor(&mut self) -> Result<Accessor> {
        if self.peek_string("val(") {
            self.consume_string("val(")?;
            self.skip_whitespace();

            if self.peek_char(')') {
                self.consume_char(')')?;
                Ok(Accessor::val())
            } else {
                let index = self.parse_integer()?;
                self.skip_whitespace();
                self.consume_char(')')?;
                Ok(Accessor::val_index(index))
            }
        } else if self.peek_string("prop(") {
            self.consume_string("prop(")?;
            self.skip_whitespace();
            let name = self.parse_string_literal()?;
            self.skip_whitespace();
            self.consume_char(')')?;
            Ok(Accessor::prop(&name))
        } else if self.peek_string("name(") {
            self.consume_string("name(")?;
            self.skip_whitespace();
            self.consume_char(')')?;
            Ok(Accessor::Name)
        } else if self.peek_string("tag(") {
            self.consume_string("tag(")?;
            self.skip_whitespace();
            self.consume_char(')')?;
            Ok(Accessor::Tag)
        } else if self.peek_string("values(") {
            self.consume_string("values(")?;
            self.skip_whitespace();
            self.consume_char(')')?;
            Ok(Accessor::Values)
        } else if self.peek_string("props(") {
            self.consume_string("props(")?;
            self.skip_whitespace();
            self.consume_char(')')?;
            Ok(Accessor::Props)
        } else if self.is_at_identifier_start() {
            // Plain identifier - shorthand for prop(identifier)
            let name = self.parse_identifier()?;
            Ok(Accessor::property(&name))
        } else {
            Err(self.error("Expected accessor (val, prop, name, tag, etc.) or identifier").into())
        }
    }

    /// Try to parse a selector operator
    fn try_parse_selector_operator(&mut self) -> Result<Option<SelectorOperator>> {
        self.skip_whitespace();

        if self.consume_optional_string(">>") {
            Ok(Some(SelectorOperator::Descendant))
        } else if self.consume_optional_string(">") {
            Ok(Some(SelectorOperator::Child))
        } else if self.consume_optional_string("++") {
            Ok(Some(SelectorOperator::FollowingSibling))
        } else if self.consume_optional_string("+") {
            Ok(Some(SelectorOperator::ImmediateSibling))
        } else {
            Ok(None)
        }
    }

    /// Try to parse a matcher operator
    fn try_parse_matcher_operator(&mut self) -> Result<Option<MatcherOperator>> {
        if self.consume_optional_string(">=") {
            Ok(Some(MatcherOperator::GreaterThanOrEqual))
        } else if self.consume_optional_string("<=") {
            Ok(Some(MatcherOperator::LessThanOrEqual))
        } else if self.consume_optional_string("!=") {
            Ok(Some(MatcherOperator::NotEqual))
        } else if self.consume_optional_string("^=") {
            Ok(Some(MatcherOperator::StartsWith))
        } else if self.consume_optional_string("$=") {
            Ok(Some(MatcherOperator::EndsWith))
        } else if self.consume_optional_string("*=") {
            Ok(Some(MatcherOperator::Contains))
        } else if self.consume_optional_string("=") {
            Ok(Some(MatcherOperator::Equal))
        } else if self.consume_optional_string(">") {
            Ok(Some(MatcherOperator::GreaterThan))
        } else if self.consume_optional_string("<") {
            Ok(Some(MatcherOperator::LessThan))
        } else {
            Ok(None)
        }
    }

    /// Parse matcher value: string, number, keyword, or type
    fn parse_matcher_value(&mut self) -> Result<MatcherValue> {
        self.skip_whitespace();

        // Try type annotation (foo)
        if self.peek_char('(') {
            self.consume_char('(')?;
            let type_name = self.parse_identifier()?;
            self.consume_char(')')?;
            return Ok(MatcherValue::Type(type_name));
        }

        // Try string literal
        if self.peek_char('"') || self.peek_char('\'') {
            let string_val = self.parse_string_literal()?;
            return Ok(MatcherValue::String(string_val));
        }

        // Try number
        if self.is_at_number_start() {
            let number = self.parse_number()?;
            return Ok(MatcherValue::Number(number));
        }

        // Try keyword (true, false, null)
        if self.is_at_identifier_start() {
            let keyword = self.parse_identifier()?;
            match keyword.as_str() {
                "true" | "false" | "null" => Ok(MatcherValue::Keyword(keyword)),
                _ => Ok(MatcherValue::String(keyword)), // Treat as string
            }
        } else {
            Err(self.error("Expected value (string, number, keyword, or type)").into())
        }
    }

    /// Parse identifier
    fn parse_identifier(&mut self) -> Result<String> {
        if !self.is_at_identifier_start() {
            return Err(self.error("Expected identifier").into());
        }

        let start = self.pos;
        self.advance(); // Skip first character

        while self.pos < self.chars.len() && self.is_identifier_char(self.chars[self.pos]) {
            self.advance();
        }

        Ok(self.chars[start..self.pos].iter().collect())
    }

    /// Parse string literal (quoted)
    fn parse_string_literal(&mut self) -> Result<String> {
        let quote_char = if self.peek_char('"') {
            '"'
        } else if self.peek_char('\'') {
            '\''
        } else {
            return Err(self.error("Expected string literal").into());
        };

        self.consume_char(quote_char)?;
        let mut result = String::new();

        while !self.is_at_end() && !self.peek_char(quote_char) {
            if self.peek_char('\\') {
                self.advance(); // Skip backslash
                if self.is_at_end() {
                    return Err(self.error("Unterminated escape sequence").into());
                }
                let escaped_char = self.current_char();
                self.advance();

                match escaped_char {
                    'n' => result.push('\n'),
                    't' => result.push('\t'),
                    'r' => result.push('\r'),
                    '\\' => result.push('\\'),
                    '"' => result.push('"'),
                    '\'' => result.push('\''),
                    _ => {
                        result.push('\\');
                        result.push(escaped_char);
                    }
                }
            } else {
                result.push(self.current_char());
                self.advance();
            }
        }

        if self.is_at_end() {
            return Err(self.error("Unterminated string literal").into());
        }

        self.consume_char(quote_char)?;
        Ok(result)
    }

    /// Parse integer
    fn parse_integer(&mut self) -> Result<i64> {
        if !self.is_at_number_start() {
            return Err(self.error("Expected integer").into());
        }

        let start = self.pos;

        if self.peek_char('-') {
            self.advance();
        }

        while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() {
            self.advance();
        }

        let num_str: String = self.chars[start..self.pos].iter().collect();
        num_str.parse().map_err(|_| self.error("Invalid integer").into())
    }

    /// Parse number (integer or float)
    fn parse_number(&mut self) -> Result<f64> {
        if !self.is_at_number_start() {
            return Err(self.error("Expected number").into());
        }

        let start = self.pos;

        if self.peek_char('-') {
            self.advance();
        }

        // Parse integer part
        while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() {
            self.advance();
        }

        // Parse decimal part if present
        if self.peek_char('.') {
            self.advance();
            while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() {
                self.advance();
            }
        }

        // Parse exponent if present
        if self.peek_char('e') || self.peek_char('E') {
            self.advance();
            if self.peek_char('+') || self.peek_char('-') {
                self.advance();
            }
            while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_digit() {
                self.advance();
            }
        }

        let num_str: String = self.chars[start..self.pos].iter().collect();
        num_str.parse().map_err(|_| self.error("Invalid number").into())
    }

    // Helper methods for parsing

    fn skip_whitespace(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.advance();
        }
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn current_char(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.chars[self.pos]
        }
    }

    fn peek_char(&self, expected: char) -> bool {
        self.current_char() == expected
    }

    fn peek_string(&self, s: &str) -> bool {
        if self.pos + s.len() > self.chars.len() {
            return false;
        }
        let slice: String = self.chars[self.pos..self.pos + s.len()].iter().collect();
        slice == s
    }

    fn advance(&mut self) {
        if self.pos < self.chars.len() {
            self.pos += 1;
        }
    }

    fn consume_char(&mut self, expected: char) -> Result<()> {
        if self.peek_char(expected) {
            self.advance();
            Ok(())
        } else {
            Err(self.error(&format!("Expected '{}'", expected)).into())
        }
    }

    fn consume_string(&mut self, expected: &str) -> Result<()> {
        if self.peek_string(expected) {
            for _ in 0..expected.len() {
                self.advance();
            }
            Ok(())
        } else {
            Err(self.error(&format!("Expected '{}'", expected)).into())
        }
    }

    fn consume_optional_string(&mut self, s: &str) -> bool {
        if self.peek_string(s) {
            for _ in 0..s.len() {
                self.advance();
            }
            true
        } else {
            false
        }
    }

    fn is_at_identifier_start(&self) -> bool {
        let ch = self.current_char();
        ch.is_alphabetic() || ch == '_'
    }

    fn is_identifier_char(&self, ch: char) -> bool {
        ch.is_alphanumeric() || ch == '_' || ch == '-'
    }

    fn is_at_number_start(&self) -> bool {
        let ch = self.current_char();
        ch.is_ascii_digit() || ch == '-'
    }

    fn error(&self, message: &str) -> KqError {
        let span = if self.is_at_end() {
            (self.pos.saturating_sub(1), self.pos).into()
        } else {
            (self.pos, self.pos + 1).into()
        };

        KqError::query_error(self.input, span, message.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_node() {
        let query = parse_query("package").unwrap();
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "package");
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_parse_top() {
        let query = parse_query("top()").unwrap();
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Top => {}
            _ => panic!("Expected top filter"),
        }
    }

    #[test]
    fn test_parse_all_elements() {
        let query = parse_query("[]").unwrap();
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert!(matchers.node_name.is_none());
                assert_eq!(matchers.accessor_matchers.len(), 1);
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_parse_child_selector() {
        let query = parse_query("package > dependencies").unwrap();
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "package");
            }
            _ => panic!("Expected matchers filter"),
        }

        assert_eq!(selector.chain.len(), 1);
        let (op, filter) = &selector.chain[0];
        assert_eq!(op, &SelectorOperator::Child);
        match filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "dependencies");
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_parse_descendant_selector() {
        let query = parse_query("package >> name").unwrap();
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        assert_eq!(selector.chain.len(), 1);
        let (op, _) = &selector.chain[0];
        assert_eq!(op, &SelectorOperator::Descendant);
    }

    #[test]
    fn test_parse_multiple_selectors() {
        let query = parse_query("package >> name || dependencies > []").unwrap();
        assert_eq!(query.selectors.len(), 2);
    }

    #[test]
    fn test_parse_with_type_matcher() {
        let query = parse_query("(foo)").unwrap();
        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                match &matchers.type_matcher {
                    Some(TypeMatcher::Specific(name)) => assert_eq!(name, "foo"),
                    _ => panic!("Expected specific type matcher"),
                }
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_parse_with_accessor() {
        let query = parse_query("dependencies[platform]").unwrap();
        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "dependencies");
                assert_eq!(matchers.accessor_matchers.len(), 1);
                match &matchers.accessor_matchers[0] {
                    AccessorMatcher::Simple(Accessor::Property(name)) => {
                        assert_eq!(name, "platform");
                    }
                    _ => panic!("Expected property accessor"),
                }
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_parse_with_comparison() {
        let query = parse_query(r#"dependencies[prop("platform") = "windows"]"#).unwrap();
        let selector = &query.selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.accessor_matchers.len(), 1);
                match &matchers.accessor_matchers[0] {
                    AccessorMatcher::Comparison { accessor, operator, value } => {
                        match accessor {
                            Accessor::Prop(name) => assert_eq!(name, "platform"),
                            _ => panic!("Expected prop accessor"),
                        }
                        assert_eq!(operator, &MatcherOperator::Equal);
                        match value {
                            MatcherValue::String(s) => assert_eq!(s, "windows"),
                            _ => panic!("Expected string value"),
                        }
                    }
                    _ => panic!("Expected comparison matcher"),
                }
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_parse_error_empty() {
        let result = parse_query("");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_error_invalid_syntax() {
        let result = parse_query("package >>");
        assert!(result.is_err());
    }

    #[test]
    fn test_complex_query() {
        let query = parse_query("top() > package >> dependencies[platform] > []").unwrap();
        assert_eq!(query.selectors.len(), 1);

        let selector = &query.selectors[0];
        // Should start with top()
        match &selector.filter {
            Filter::Top => {}
            _ => panic!("Expected top filter"),
        }

        // Should have a chain of 3 operations
        assert_eq!(selector.chain.len(), 3);
    }
}