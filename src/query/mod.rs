mod ast;
mod parser;

use std::ops::{Deref, DerefMut};

pub use ast::*;
pub use parser::*;

use crate::error::Result;
use kdl::{KdlDocument, KdlNode, KdlValue};

/// Parse a query string into a Query AST
pub fn parse(input: &str) -> Result<Query> {
    parser::parse_query(input)
}

/// Result of executing a query - wraps a KdlDocument as all results should be valid KDL
#[derive(Debug, Clone)]
pub struct QueryResult {
    document: KdlDocument,
    /// Indicates if this result represents the document root (from top())
    is_document_root: bool,
}

impl QueryResult {
    /// Create a new QueryResult from a KdlDocument
    pub fn new(document: KdlDocument) -> Self {
        Self {
            document,
            is_document_root: false,
        }
    }

    /// Create an empty QueryResult
    pub fn empty() -> Self {
        Self {
            document: KdlDocument::new(),
            is_document_root: false,
        }
    }

    /// Create QueryResult from nodes
    pub fn from_nodes(nodes: Vec<KdlNode>) -> Self {
        let mut document = KdlDocument::new();
        for node in nodes {
            document.nodes_mut().push(node);
        }
        Self {
            document,
            is_document_root: false,
        }
    }

    /// Create QueryResult from values by wrapping them in synthetic nodes
    pub fn from_values(values: Vec<KdlValue>) -> Self {
        let mut document = KdlDocument::new();
        for (i, value) in values.into_iter().enumerate() {
            let mut node = KdlNode::new(format!("value_{}", i));
            node.entries_mut().push(kdl::KdlEntry::new(value));
            document.nodes_mut().push(node);
        }
        Self {
            document,
            is_document_root: false,
        }
    }

    /// Create QueryResult from strings by wrapping them in synthetic nodes
    pub fn from_strings(strings: Vec<String>) -> Self {
        let mut document = KdlDocument::new();
        for (i, string) in strings.into_iter().enumerate() {
            let mut node = KdlNode::new(format!("string_{}", i));
            node.entries_mut()
                .push(kdl::KdlEntry::new(KdlValue::String(string)));
            document.nodes_mut().push(node);
        }
        Self {
            document,
            is_document_root: false,
        }
    }

    /// Check if the result is empty
    pub fn is_empty(&self) -> bool {
        self.document.nodes().is_empty()
    }

    /// Get the number of top-level nodes in the result
    pub fn len(&self) -> usize {
        self.document.nodes().len()
    }

    /// Get a reference to the underlying KdlDocument
    pub fn document(&self) -> &KdlDocument {
        &self.document
    }

    /// Get a mutable reference to the underlying KdlDocument
    pub fn document_mut(&mut self) -> &mut KdlDocument {
        &mut self.document
    }

    /// Convert to the underlying KdlDocument
    pub fn into_document(self) -> KdlDocument {
        self.document
    }

    /// Get the nodes from the document
    pub fn nodes(&self) -> &[KdlNode] {
        self.document.nodes()
    }

    /// Create a document root result (for top())
    pub fn document_root(document: &KdlDocument) -> Self {
        // For document root, we store the actual top-level nodes but mark it as root
        Self {
            document: document.clone(),
            is_document_root: true,
        }
    }

    /// Check if this result represents the document root
    pub fn is_document_root(&self) -> bool {
        self.is_document_root
    }
}

impl Deref for QueryResult {
    type Target = KdlDocument;

    fn deref(&self) -> &Self::Target {
        &self.document
    }
}

impl DerefMut for QueryResult {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.document
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_query() {
        let query = parse("node").unwrap();

        let Query { selectors } = query;
        assert_eq!(selectors.len(), 1);

        let selector = &selectors[0];
        match &selector.filter {
            Filter::Matchers(matchers) => {
                assert_eq!(matchers.node_name.as_ref().unwrap(), "node");
            }
            _ => panic!("Expected matchers filter"),
        }
    }

    #[test]
    fn test_query_result_empty() {
        let result = QueryResult::empty();
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_query_result_nodes() {
        let nodes = vec![];
        let result = QueryResult::from_nodes(nodes);
        assert!(result.is_empty());
        assert_eq!(result.len(), 0);

        // Test with actual nodes
        let node = KdlNode::new("test");
        let result = QueryResult::from_nodes(vec![node.clone()]);
        assert!(!result.is_empty());
        assert_eq!(result.len(), 1);
        assert_eq!(result.nodes()[0].name().value(), "test");
    }

    #[test]
    fn test_query_result_from_values() {
        let values = vec![KdlValue::String("hello".to_string())];
        let result = QueryResult::from_values(values);
        assert!(!result.is_empty());
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_query_result_from_strings() {
        let strings = vec!["hello".to_string(), "world".to_string()];
        let result = QueryResult::from_strings(strings);
        assert!(!result.is_empty());
        assert_eq!(result.len(), 2);
    }
}
