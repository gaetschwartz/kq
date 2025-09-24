mod executor;
mod selector_ops;

pub use selector_ops::*;

use crate::error::Result;
use crate::query::{Query, QueryResult, Selector};
use kdl::KdlDocument;

/// Execute a query against a KDL document
pub fn execute(document: &KdlDocument, query: &Query) -> Result<QueryResult> {
    let mut executor = QueryExecutor::new(document);
    executor.execute_query(query)
}

/// Main query executor that maintains state during execution
pub struct QueryExecutor<'a> {
    document: &'a KdlDocument,
}

impl<'a> QueryExecutor<'a> {
    pub fn new(document: &'a KdlDocument) -> Self {
        Self { document }
    }

    pub fn execute_query(&mut self, query: &Query) -> Result<QueryResult> {
        if query.selectors.is_empty() {
            return Ok(QueryResult::Empty);
        }

        // For now, we'll handle simple single-selector queries
        // More complex chaining can be added later
        if query.selectors.len() == 1 {
            self.execute_selector(
                &query.selectors[0],
                &QueryResult::Nodes(self.document.nodes().to_vec()),
            )
        } else {
            // Chain selectors
            let mut current_result = QueryResult::Nodes(self.document.nodes().to_vec());

            for selector in &query.selectors {
                current_result = self.execute_selector(selector, &current_result)?;
                if current_result.is_empty() {
                    break;
                }
            }

            Ok(current_result)
        }
    }

    fn execute_selector(&self, selector: &Selector, input: &QueryResult) -> Result<QueryResult> {
        match selector {
            Selector::Node { name, children } => {
                let nodes = self.select_nodes_by_name(input, name)?;
                if children.is_empty() {
                    Ok(QueryResult::Nodes(nodes))
                } else {
                    // Apply child selectors
                    let mut result = QueryResult::Nodes(nodes);
                    for child in children {
                        result = self.execute_selector(child, &result)?;
                    }
                    Ok(result)
                }
            }
            Selector::AllNodes { children } => {
                let nodes = self.select_all_nodes(input)?;
                if children.is_empty() {
                    Ok(QueryResult::Nodes(nodes))
                } else {
                    // Apply child selectors
                    let mut result = QueryResult::Nodes(nodes);
                    for child in children {
                        result = self.execute_selector(child, &result)?;
                    }
                    Ok(result)
                }
            }
            Selector::Property { name } => self.select_properties(input, name),
            Selector::Argument { index } => self.select_arguments_by_index(input, *index),
            Selector::NamedArgument { name } => self.select_named_arguments(input, name),
            Selector::Filter {
                selector,
                condition,
            } => self.execute_filter(input, selector, condition),
            Selector::Recursive { selector } => self.execute_recursive(input, selector),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::{Query, Selector};

    #[test]
    fn test_execute_simple_node_query() {
        let kdl = r#"
            node "value" {
                child 42
            }
            other "test"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let query = Query::new(vec![Selector::node("node")]);
        let result = execute(&kdl, &query).unwrap();

        match result {
            QueryResult::Nodes(nodes) => {
                assert_eq!(nodes.len(), 1);
                assert_eq!(nodes[0].name().value(), "node");
            }
            _ => panic!("Expected nodes result"),
        }
    }

    #[test]
    fn test_execute_all_nodes_query() {
        let kdl = r#"
            node1 "value1"
            node2 "value2"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let query = Query::new(vec![Selector::AllNodes { children: vec![] }]);
        let result = execute(&kdl, &query).unwrap();

        match result {
            QueryResult::Nodes(nodes) => {
                assert_eq!(nodes.len(), 2);
            }
            _ => panic!("Expected nodes result"),
        }
    }

    #[test]
    fn test_execute_nonexistent_node() {
        let kdl = r#"
            node "value"
        "#
        .parse::<KdlDocument>()
        .unwrap();

        let query = Query::new(vec![Selector::node("missing")]);
        let result = execute(&kdl, &query).unwrap();

        match result {
            QueryResult::Nodes(nodes) => {
                assert!(nodes.is_empty());
            }
            _ => panic!("Expected empty nodes result"),
        }
    }
}
