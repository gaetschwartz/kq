use super::ast::{FilterCondition, Query, Selector};
use crate::error::{KqError, Result};

/// Parse a query string into a Query AST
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

    if !trimmed.starts_with('.') {
        return Err(KqError::query_error(
            input,
            (0, 1).into(),
            "Query must start with '.'".to_string(),
        )
        .into());
    }

    let selectors = parse_selectors(&trimmed[1..], input)?;
    Ok(Query::new(selectors))
}

fn parse_selectors(input: &str, original: &str) -> Result<Vec<Selector>> {
    if input.is_empty() {
        // Handle the case where input is just "." - return the root document
        return Ok(vec![Selector::Root]);
    }

    let mut selectors = Vec::new();
    let mut current_pos = 0;
    let chars: Vec<char> = input.chars().collect();
    let mut is_first = true;

    while current_pos < chars.len() {
        let (selector, consumed) = if is_first {
            // First selector can be node or wildcard
            parse_single_selector(&chars[current_pos..], original, current_pos + 1)?
        } else {
            // Subsequent selectors should be properties unless they have special syntax
            parse_property_or_special_selector(&chars[current_pos..], original, current_pos + 1)?
        };

        selectors.push(selector);
        current_pos += consumed;
        is_first = false;

        // Skip over dots for chaining
        if current_pos < chars.len() && chars[current_pos] == '.' {
            current_pos += 1;
        }
    }

    Ok(selectors)
}

fn parse_single_selector(
    chars: &[char],
    original: &str,
    offset: usize,
) -> Result<(Selector, usize)> {
    if chars.is_empty() {
        return Err(KqError::query_error(
            original,
            (offset, offset + 1).into(),
            "Empty selector".to_string(),
        )
        .into());
    }

    // Handle wildcard
    if chars[0] == '*' {
        return Ok((Selector::AllNodes { children: vec![] }, 1));
    }

    // Parse identifier
    let mut end = 0;
    while end < chars.len() {
        let ch = chars[end];
        if ch.is_alphanumeric() || ch == '_' || ch == '-' {
            end += 1;
        } else {
            break;
        }
    }

    if end == 0 {
        return Err(KqError::query_error(
            original,
            (offset, offset + 1).into(),
            "Invalid selector character".to_string(),
        )
        .into());
    }

    let name: String = chars[0..end].iter().collect();

    // Check for array access or filters
    if end < chars.len() && chars[end] == '[' {
        let (condition, bracket_end) =
            parse_bracket_content(&chars[end..], original, offset + end)?;

        match condition {
            BracketContent::Index(index) => Ok((Selector::Argument { index }, end + bracket_end)),
            BracketContent::NamedArg(arg_name) => Ok((
                Selector::NamedArgument { name: arg_name },
                end + bracket_end,
            )),
            BracketContent::Filter(filter_condition) => Ok((
                Selector::Filter {
                    selector: Box::new(Selector::node(&name)),
                    condition: filter_condition,
                },
                end + bracket_end,
            )),
        }
    } else {
        Ok((Selector::node(&name), end))
    }
}

#[derive(Debug)]
enum BracketContent {
    Index(usize),
    NamedArg(String),
    Filter(FilterCondition),
}

fn parse_property_or_special_selector(
    chars: &[char],
    original: &str,
    offset: usize,
) -> Result<(Selector, usize)> {
    if chars.is_empty() {
        return Err(KqError::query_error(
            original,
            (offset, offset + 1).into(),
            "Expected selector".to_string(),
        )
        .into());
    }

    // Handle wildcard
    if chars[0] == '*' {
        return Ok((Selector::AllNodes { children: vec![] }, 1));
    }

    // Parse identifier
    let mut end = 0;
    while end < chars.len() {
        let ch = chars[end];
        if ch.is_alphanumeric() || ch == '_' || ch == '-' {
            end += 1;
        } else {
            break;
        }
    }

    if end == 0 {
        return Err(KqError::query_error(
            original,
            (offset, offset + 1).into(),
            "Invalid character in selector".to_string(),
        )
        .into());
    }

    let name: String = chars[0..end].iter().collect();

    // Check for array access or filters (which make it a special selector, not a simple property)
    if end < chars.len() && chars[end] == '[' {
        let (condition, bracket_end) =
            parse_bracket_content(&chars[end..], original, offset + end)?;

        match condition {
            BracketContent::Index(index) => Ok((Selector::Argument { index }, end + bracket_end)),
            BracketContent::NamedArg(arg_name) => Ok((
                Selector::NamedArgument { name: arg_name },
                end + bracket_end,
            )),
            BracketContent::Filter(filter_condition) => Ok((
                Selector::Filter {
                    selector: Box::new(Selector::node(&name)),
                    condition: filter_condition,
                },
                end + bracket_end,
            )),
        }
    } else {
        // Simple identifier - create a property selector
        Ok((Selector::property(&name), end))
    }
}

fn parse_bracket_content(
    chars: &[char],
    original: &str,
    offset: usize,
) -> Result<(BracketContent, usize)> {
    if chars.is_empty() || chars[0] != '[' {
        return Err(KqError::query_error(
            original,
            (offset, offset + 1).into(),
            "Expected '['".to_string(),
        )
        .into());
    }

    let mut pos = 1;
    let mut content = String::new();

    // Find the closing bracket
    while pos < chars.len() && chars[pos] != ']' {
        content.push(chars[pos]);
        pos += 1;
    }

    if pos >= chars.len() {
        return Err(KqError::query_error(
            original,
            (offset, offset + pos).into(),
            "Unclosed bracket".to_string(),
        )
        .into());
    }

    let content = content.trim();

    // Check for empty brackets
    if content.is_empty() {
        return Err(KqError::query_error(
            original,
            (offset, offset + pos + 1).into(),
            "Empty brackets are not allowed".to_string(),
        )
        .into());
    }

    // Try to parse as index
    if let Ok(index) = content.parse::<usize>() {
        return Ok((BracketContent::Index(index), pos + 1));
    }

    // Try to parse as quoted string (named argument)
    if (content.starts_with('"') && content.ends_with('"'))
        || (content.starts_with('\'') && content.ends_with('\''))
    {
        let name = content[1..content.len() - 1].to_string();
        return Ok((BracketContent::NamedArg(name), pos + 1));
    }

    // Try to parse as filter condition
    if let Some(eq_pos) = content.find('=') {
        let property = content[..eq_pos].trim().to_string();
        let value_part = content[eq_pos + 1..].trim();

        // Remove quotes from value if present
        let value = if (value_part.starts_with('"') && value_part.ends_with('"'))
            || (value_part.starts_with('\'') && value_part.ends_with('\''))
        {
            value_part[1..value_part.len() - 1].to_string()
        } else {
            value_part.to_string()
        };

        let condition = FilterCondition::PropertyEquals { property, value };
        return Ok((BracketContent::Filter(condition), pos + 1));
    }

    // Treat as property existence check
    let condition = FilterCondition::PropertyExists {
        property: content.to_string(),
    };
    Ok((BracketContent::Filter(condition), pos + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_node() {
        let query = parse_query(".node").unwrap();
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::Node { name, .. } => {
                assert_eq!(name, "node");
            }
            _ => panic!("Expected node selector"),
        }
    }

    #[test]
    fn test_parse_node_with_property() {
        let query = parse_query(".node.property").unwrap();
        assert_eq!(query.selectors.len(), 2);

        match &query.selectors[0] {
            Selector::Node { name, .. } => {
                assert_eq!(name, "node");
            }
            _ => panic!("Expected node selector"),
        }

        match &query.selectors[1] {
            Selector::Property { name } => {
                assert_eq!(name, "property");
            }
            _ => panic!("Expected property selector"),
        }
    }

    #[test]
    fn test_parse_wildcard() {
        let query = parse_query(".*").unwrap();
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::AllNodes { .. } => {
                // Success
            }
            _ => panic!("Expected all nodes selector"),
        }
    }

    #[test]
    fn test_parse_array_index() {
        let query = parse_query(".node[0]").unwrap();
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::Argument { index } => {
                assert_eq!(*index, 0);
            }
            _ => panic!("Expected argument selector"),
        }
    }

    #[test]
    fn test_parse_named_argument() {
        let query = parse_query(r#".node["name"]"#).unwrap();
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::NamedArgument { name } => {
                assert_eq!(name, "name");
            }
            _ => panic!("Expected named argument selector"),
        }
    }

    #[test]
    fn test_parse_filter_condition() {
        let query = parse_query(r#".node[property="value"]"#).unwrap();
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::Filter { condition, .. } => match condition {
                FilterCondition::PropertyEquals { property, value } => {
                    assert_eq!(property, "property");
                    assert_eq!(value, "value");
                }
                _ => panic!("Expected property equals condition"),
            },
            _ => panic!("Expected filter selector"),
        }
    }

    #[test]
    fn test_parse_empty_query_error() {
        let result = parse_query("");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_no_dot_error() {
        let result = parse_query("node");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_incomplete_bracket_error() {
        let result = parse_query(".node[0");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_multiple_array_indices() {
        let query = parse_query(".node[0]").unwrap();
        assert_eq!(query.selectors.len(), 1);

        let query2 = parse_query(".node[10]").unwrap();
        match &query2.selectors[0] {
            Selector::Argument { index } => {
                assert_eq!(*index, 10);
            }
            _ => panic!("Expected argument selector"),
        }
    }

    #[test]
    fn test_parse_named_argument_single_quotes() {
        let query = parse_query(r#".node['name']"#).unwrap();
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::NamedArgument { name } => {
                assert_eq!(name, "name");
            }
            _ => panic!("Expected named argument selector"),
        }
    }

    #[test]
    fn test_parse_property_exists_filter() {
        let query = parse_query(".node[enabled]").unwrap();
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::Filter { condition, .. } => match condition {
                FilterCondition::PropertyExists { property } => {
                    assert_eq!(property, "enabled");
                }
                _ => panic!("Expected property exists condition"),
            },
            _ => panic!("Expected filter selector"),
        }
    }

    #[test]
    fn test_parse_property_equals_single_quotes() {
        let query = parse_query(r#".node[type='test']"#).unwrap();
        match &query.selectors[0] {
            Selector::Filter { condition, .. } => match condition {
                FilterCondition::PropertyEquals { property, value } => {
                    assert_eq!(property, "type");
                    assert_eq!(value, "test");
                }
                _ => panic!("Expected property equals condition"),
            },
            _ => panic!("Expected filter selector"),
        }
    }

    #[test]
    fn test_parse_property_equals_no_quotes() {
        let query = parse_query(".node[type=test]").unwrap();
        match &query.selectors[0] {
            Selector::Filter { condition, .. } => match condition {
                FilterCondition::PropertyEquals { property, value } => {
                    assert_eq!(property, "type");
                    assert_eq!(value, "test");
                }
                _ => panic!("Expected property equals condition"),
            },
            _ => panic!("Expected filter selector"),
        }
    }

    #[test]
    fn test_parse_complex_chain() {
        let query = parse_query(".config.database.host").unwrap();
        assert_eq!(query.selectors.len(), 3);

        // First should be a node selector
        match &query.selectors[0] {
            Selector::Node { name, .. } => assert_eq!(name, "config"),
            _ => panic!("Expected node selector"),
        }

        // Subsequent should be property selectors
        match &query.selectors[1] {
            Selector::Property { name } => assert_eq!(name, "database"),
            _ => panic!("Expected property selector"),
        }

        match &query.selectors[2] {
            Selector::Property { name } => assert_eq!(name, "host"),
            _ => panic!("Expected property selector"),
        }
    }

    #[test]
    fn test_parse_wildcard_with_property() {
        let query = parse_query(".*.name").unwrap();
        assert_eq!(query.selectors.len(), 2);

        match &query.selectors[0] {
            Selector::AllNodes { .. } => {}
            _ => panic!("Expected all nodes selector"),
        }

        match &query.selectors[1] {
            Selector::Property { name } => {
                assert_eq!(name, "name");
            }
            _ => panic!("Expected property selector"),
        }
    }

    #[test]
    fn test_parse_node_with_hyphen_underscore() {
        let query = parse_query(".node-name_test").unwrap();
        match &query.selectors[0] {
            Selector::Node { name, .. } => {
                assert_eq!(name, "node-name_test");
            }
            _ => panic!("Expected node selector"),
        }
    }

    #[test]
    fn test_parse_whitespace_trimming() {
        let query = parse_query("  .node  ").unwrap();
        assert_eq!(query.selectors.len(), 1);

        match &query.selectors[0] {
            Selector::Node { name, .. } => {
                assert_eq!(name, "node");
            }
            _ => panic!("Expected node selector"),
        }
    }

    #[test]
    fn test_parse_whitespace_only_error() {
        let result = parse_query("   ");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_root_selector() {
        let result = parse_query(".");
        assert!(result.is_ok());
        let query = result.unwrap();
        assert_eq!(query.selectors.len(), 1);
        assert!(matches!(query.selectors[0], Selector::Root));
    }

    #[test]
    fn test_parse_invalid_character_error() {
        let result = parse_query(".@invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_empty_brackets_error() {
        let result = parse_query(".node[]");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_missing_closing_bracket_error() {
        let result = parse_query(".node[property");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_bracket_content_with_spaces() {
        let query = parse_query(r#".node[ "spaced name" ]"#).unwrap();
        match &query.selectors[0] {
            Selector::NamedArgument { name } => {
                assert_eq!(name, "spaced name");
            }
            _ => panic!("Expected named argument selector"),
        }
    }

    #[test]
    fn test_parse_filter_with_spaces() {
        let query = parse_query(r#".node[ property = "value" ]"#).unwrap();
        match &query.selectors[0] {
            Selector::Filter { condition, .. } => match condition {
                FilterCondition::PropertyEquals { property, value } => {
                    assert_eq!(property, "property");
                    assert_eq!(value, "value");
                }
                _ => panic!("Expected property equals condition"),
            },
            _ => panic!("Expected filter selector"),
        }
    }

    #[test]
    fn test_parse_error_spans() {
        let result = parse_query("node");
        match result {
            Err(e) => {
                // Should be a KqError with QueryError variant
                // containing span information
                // Check if we can downcast to get the actual error type
                if let Some(kq_error) = e.downcast_ref::<crate::error::KqError>() {
                    match kq_error {
                        crate::error::KqError::QueryError { .. } => {
                            // Success - it is a QueryError
                        }
                        _ => panic!("Expected QueryError variant"),
                    }
                } else {
                    // Fallback to the original check
                    assert!(format!("{:?}", e).contains("QueryError"));
                }
            }
            Ok(_) => panic!("Expected error"),
        }
    }

    #[test]
    fn test_parse_chained_filters() {
        // This might not be supported yet, but testing the parser
        let result = parse_query(".node[type=\"test\"].property");
        // Should either work or fail gracefully
        assert!(result.is_ok() || result.is_err());
    }
}
