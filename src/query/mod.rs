mod ast;
mod parser;

pub use ast::*;
pub use parser::*;

use crate::error::Result;
use kdl::{KdlNode, KdlValue};

/// Parse a query string into a Query AST
pub fn parse(input: &str) -> Result<Query> {
    parser::parse_query(input)
}

/// Result of executing a query
#[derive(Debug, Clone)]
pub enum QueryResult {
    /// Selected nodes
    Nodes(Vec<KdlNode>),
    /// Selected values (properties, arguments)
    Values(Vec<KdlValue>),
    /// Selected strings (for node names, property names)
    Strings(Vec<String>),
    /// No results found
    Empty,
}

impl QueryResult {
    pub fn is_empty(&self) -> bool {
        match self {
            QueryResult::Nodes(nodes) => nodes.is_empty(),
            QueryResult::Values(values) => values.is_empty(),
            QueryResult::Strings(strings) => strings.is_empty(),
            QueryResult::Empty => true,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            QueryResult::Nodes(nodes) => nodes.len(),
            QueryResult::Values(values) => values.len(),
            QueryResult::Strings(strings) => strings.len(),
            QueryResult::Empty => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_query() {
        let query = parse(".node").unwrap();

        match query {
            Query { selectors } => {
                assert_eq!(selectors.len(), 1);
                match &selectors[0] {
                    Selector::Node { name, .. } => {
                        assert_eq!(name, "node");
                    }
                    _ => panic!("Expected node selector"),
                }
            }
        }
    }

    #[test]
    fn test_query_result_empty() {
        let result = QueryResult::Empty;
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_query_result_nodes() {
        let nodes = vec![];
        let result = QueryResult::Nodes(nodes);
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);
    }
}
