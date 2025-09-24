pub mod cli;
pub mod error;
pub mod operations;
pub mod output;
pub mod query;

pub use error::{KqError, Result};

use kdl::KdlDocument;
use miette::Result as MietteResult;
use std::fs;
use std::path::Path;

/// Core KQ engine for processing KDL documents
pub struct KqEngine {
    document: KdlDocument,
}

impl KqEngine {
    /// Create a new KQ engine from a KDL document
    pub fn new(document: KdlDocument) -> Self {
        Self { document }
    }

    /// Load a KDL document from a file
    pub fn from_file<P: AsRef<Path>>(path: P) -> MietteResult<Self> {
        let content = fs::read_to_string(&path).map_err(|e| KqError::IoError {
            path: path.as_ref().to_path_buf(),
            source: e,
        })?;

        let document = content
            .parse::<KdlDocument>()
            .map_err(|e| KqError::ParseError { source: e })?;

        Ok(Self::new(document))
    }

    /// Load a KDL document from a string
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(input: &str) -> MietteResult<Self> {
        let document = input
            .parse::<KdlDocument>()
            .map_err(|e| KqError::ParseError { source: e })?;

        Ok(Self::new(document))
    }

    /// Execute a query against the document
    pub fn query(&self, query_str: &str) -> MietteResult<query::QueryResult> {
        let query = query::parse(query_str)?;
        operations::execute(&self.document, &query)
    }

    /// Get the underlying document
    pub fn document(&self) -> &KdlDocument {
        &self.document
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_from_str() {
        let kdl = r#"
            node "value" {
                child 42
            }
        "#;

        let engine = KqEngine::from_str(kdl).unwrap();
        assert_eq!(engine.document().nodes().len(), 1);
    }

    #[test]
    fn test_engine_query_basic() {
        let kdl = r#"
            node "value" {
                child 42
            }
        "#;

        let engine = KqEngine::from_str(kdl).unwrap();
        let result = engine.query(".node").unwrap();

        match result {
            query::QueryResult::Nodes(nodes) => {
                assert_eq!(nodes.len(), 1);
                assert_eq!(nodes[0].name().value(), "node");
            }
            _ => panic!("Expected nodes result"),
        }
    }
}
